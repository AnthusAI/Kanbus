import { CfnOutput, Duration, RemovalPolicy, Stack } from "aws-cdk-lib";
import * as apigatewayv2 from "aws-cdk-lib/aws-apigatewayv2";
import * as acm from "aws-cdk-lib/aws-certificatemanager";
import * as cognito from "aws-cdk-lib/aws-cognito";
import { Construct } from "constructs";
import { KanbusApi, KanbusApiLambdaProps } from "./kanbusApi";

export type KanbusTenantMode =
  | { readonly mode: "multi"; readonly operators: string[] }
  | { readonly mode: "single"; readonly tenant: string };

export interface KanbusCloudIdentity {
  /** Prefix of the Cognito hosted sign-in domain; must be unique in the region. */
  readonly signInDomainPrefix: string;
  /** Fixed loopback callback the CLI listens on; registered on the app client. */
  readonly loopbackCallbackUri?: string;
}

export interface KanbusCloudBroker {
  /** Function URL of the cli-login broker deployed for this product. */
  readonly endpoint: string;
}

export interface KanbusCloudProps {
  readonly environmentName: string;
  readonly archiveRetentionDays: number;
  /** Public name of the deployment, for example boards.example.com. Every URL is on it. */
  readonly domainName: string;
  readonly certificate: acm.ICertificate;
  readonly tenants: KanbusTenantMode;
  readonly identity: KanbusCloudIdentity;
  readonly broker: KanbusCloudBroker;
  readonly lambda?: KanbusApiLambdaProps;
  readonly removalPolicy?: RemovalPolicy;
}

const DEFAULT_LOOPBACK_CALLBACK_URI = "http://127.0.0.1:5182/oauth/callback";
const DOMAIN_NAME_PATTERN = /^(?=.{1,253}$)([a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z]{2,}$/;
const TENANT_PATTERN = /^[a-z0-9][a-z0-9._-]{0,127}$/;

function validateCloudProps(props: KanbusCloudProps): void {
  if (!DOMAIN_NAME_PATTERN.test(props.domainName)) {
    throw new Error("domainName must be a lowercase DNS name such as boards.example.com.");
  }
  if (props.tenants.mode === "single" && !TENANT_PATTERN.test(props.tenants.tenant)) {
    throw new Error("tenants.tenant must be a valid tenant name in single mode.");
  }
  if (props.tenants.mode === "multi" && props.tenants.operators.length === 0) {
    throw new Error("Multi-tenant mode needs at least one operator to create tenants.");
  }
  if (!props.broker.endpoint.startsWith("https://")) {
    throw new Error("broker.endpoint must be an https URL.");
  }
}

/**
 * A complete Kanbus cloud deployment: the API with its bucket and table, a Cognito user
 * pool and public PKCE-only app client for the CLI, the deployment's public domain, and the
 * discovery document `kanbus login` reads. The same construct serves a hosted multi-tenant
 * service, a self-deployed install and a dedicated install; they differ only in props.
 */
export class KanbusCloud extends Construct {
  public readonly api: KanbusApi;
  public readonly userPool: cognito.UserPool;
  public readonly appClient: cognito.UserPoolClient;
  public readonly discoveryUrl: string;

  public constructor(scope: Construct, id: string, props: KanbusCloudProps) {
    super(scope, id);
    validateCloudProps(props);
    const removalPolicy = props.removalPolicy ?? RemovalPolicy.RETAIN;
    const loopbackCallbackUri =
      props.identity.loopbackCallbackUri ?? DEFAULT_LOOPBACK_CALLBACK_URI;
    const remoteCallbackUri = `https://${props.domainName}/cli/callback`;

    this.userPool = new cognito.UserPool(this, "UserPool", {
      selfSignUpEnabled: false,
      signInAliases: { email: true },
      autoVerify: { email: true },
      standardAttributes: { email: { required: true, mutable: false } },
      accountRecovery: cognito.AccountRecovery.EMAIL_ONLY,
      mfa: cognito.Mfa.OPTIONAL,
      mfaSecondFactor: { otp: true, sms: false },
      passwordPolicy: { minLength: 14 },
      removalPolicy,
    });
    const signInDomain = this.userPool.addDomain("SignInDomain", {
      cognitoDomain: { domainPrefix: props.identity.signInDomainPrefix },
    });
    this.appClient = this.userPool.addClient("CliClient", {
      generateSecret: false,
      authFlows: { userSrp: false, userPassword: false, adminUserPassword: false },
      oAuth: {
        flows: { authorizationCodeGrant: true },
        scopes: [cognito.OAuthScope.OPENID, cognito.OAuthScope.EMAIL],
        callbackUrls: [loopbackCallbackUri, remoteCallbackUri],
      },
      preventUserExistenceErrors: true,
      accessTokenValidity: Duration.hours(1),
      idTokenValidity: Duration.hours(1),
      refreshTokenValidity: Duration.days(30),
      enableTokenRevocation: true,
    });
    const oauthDomain = signInDomain.baseUrl();
    const discoveryDocument = {
      protocol: 1,
      api_endpoint: `https://${props.domainName}`,
      issuer: this.userPool.userPoolProviderUrl,
      client_id: this.appClient.userPoolClientId,
      oauth_domain: oauthDomain,
      token_endpoint: `${oauthDomain}/oauth2/token`,
      callback_uri: loopbackCallbackUri,
      broker_endpoint: props.broker.endpoint,
      remote_callback_uri: remoteCallbackUri,
      tenant_mode: props.tenants.mode,
      default_tenant: props.tenants.mode === "single" ? props.tenants.tenant : null,
    };
    const environment: Record<string, string> = {
      KANBUS_DISCOVERY_DOCUMENT: Stack.of(this).toJsonString(discoveryDocument),
    };
    if (props.tenants.mode === "multi") {
      environment.KANBUS_OPERATORS = props.tenants.operators.join(",");
    }
    this.api = new KanbusApi(this, "Api", {
      environmentName: props.environmentName,
      archiveRetentionDays: props.archiveRetentionDays,
      users: {
        issuer: this.userPool.userPoolProviderUrl,
        audiences: [this.appClient.userPoolClientId],
      },
      lambda: props.lambda,
      removalPolicy,
      environment,
      publishDiscoveryDocument: true,
      createOutputs: false,
    });
    const domainName = new apigatewayv2.DomainName(this, "DomainName", {
      domainName: props.domainName,
      certificate: props.certificate,
    });
    new apigatewayv2.ApiMapping(this, "DomainMapping", {
      api: this.api.userApi!,
      domainName,
    });
    this.discoveryUrl = `https://${props.domainName}/.well-known/kanbus-cloud.json`;
    new CfnOutput(this, "DiscoveryUrl", { value: this.discoveryUrl });
    new CfnOutput(this, "DomainTarget", {
      value: domainName.regionalDomainName,
      description: `Point a DNS alias for ${props.domainName} here`,
    });
  }
}
