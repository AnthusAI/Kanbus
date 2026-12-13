"use strict";
var __createBinding = (this && this.__createBinding) || (Object.create ? (function(o, m, k, k2) {
    if (k2 === undefined) k2 = k;
    var desc = Object.getOwnPropertyDescriptor(m, k);
    if (!desc || ("get" in desc ? !m.__esModule : desc.writable || desc.configurable)) {
      desc = { enumerable: true, get: function() { return m[k]; } };
    }
    Object.defineProperty(o, k2, desc);
}) : (function(o, m, k, k2) {
    if (k2 === undefined) k2 = k;
    o[k2] = m[k];
}));
var __setModuleDefault = (this && this.__setModuleDefault) || (Object.create ? (function(o, v) {
    Object.defineProperty(o, "default", { enumerable: true, value: v });
}) : function(o, v) {
    o["default"] = v;
});
var __importStar = (this && this.__importStar) || (function () {
    var ownKeys = function(o) {
        ownKeys = Object.getOwnPropertyNames || function (o) {
            var ar = [];
            for (var k in o) if (Object.prototype.hasOwnProperty.call(o, k)) ar[ar.length] = k;
            return ar;
        };
        return ownKeys(o);
    };
    return function (mod) {
        if (mod && mod.__esModule) return mod;
        var result = {};
        if (mod != null) for (var k = ownKeys(mod), i = 0; i < k.length; i++) if (k[i] !== "default") __createBinding(result, mod, k[i]);
        __setModuleDefault(result, mod);
        return result;
    };
})();
Object.defineProperty(exports, "__esModule", { value: true });
exports.KanbusCloud = void 0;
const aws_cdk_lib_1 = require("aws-cdk-lib");
const apigatewayv2 = __importStar(require("aws-cdk-lib/aws-apigatewayv2"));
const cognito = __importStar(require("aws-cdk-lib/aws-cognito"));
const constructs_1 = require("constructs");
const kanbusApi_1 = require("./kanbusApi");
const DEFAULT_LOOPBACK_CALLBACK_URI = "http://127.0.0.1:5182/oauth/callback";
const DOMAIN_NAME_PATTERN = /^(?=.{1,253}$)([a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z]{2,}$/;
const TENANT_PATTERN = /^[a-z0-9][a-z0-9._-]{0,127}$/;
function validateCloudProps(props) {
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
class KanbusCloud extends constructs_1.Construct {
    api;
    userPool;
    appClient;
    discoveryUrl;
    constructor(scope, id, props) {
        super(scope, id);
        validateCloudProps(props);
        const removalPolicy = props.removalPolicy ?? aws_cdk_lib_1.RemovalPolicy.RETAIN;
        const loopbackCallbackUri = props.identity.loopbackCallbackUri ?? DEFAULT_LOOPBACK_CALLBACK_URI;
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
            accessTokenValidity: aws_cdk_lib_1.Duration.hours(1),
            idTokenValidity: aws_cdk_lib_1.Duration.hours(1),
            refreshTokenValidity: aws_cdk_lib_1.Duration.days(30),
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
        const environment = {
            KANBUS_DISCOVERY_DOCUMENT: aws_cdk_lib_1.Stack.of(this).toJsonString(discoveryDocument),
        };
        if (props.tenants.mode === "multi") {
            environment.KANBUS_OPERATORS = props.tenants.operators.join(",");
        }
        this.api = new kanbusApi_1.KanbusApi(this, "Api", {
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
            api: this.api.userApi,
            domainName,
        });
        this.discoveryUrl = `https://${props.domainName}/.well-known/kanbus-cloud.json`;
        new aws_cdk_lib_1.CfnOutput(this, "DiscoveryUrl", { value: this.discoveryUrl });
        new aws_cdk_lib_1.CfnOutput(this, "DomainTarget", {
            value: domainName.regionalDomainName,
            description: `Point a DNS alias for ${props.domainName} here`,
        });
    }
}
exports.KanbusCloud = KanbusCloud;
