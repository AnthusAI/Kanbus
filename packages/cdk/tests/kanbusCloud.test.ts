import assert from "node:assert/strict";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { App, Stack } from "aws-cdk-lib";
import { Match, Template } from "aws-cdk-lib/assertions";
import * as acm from "aws-cdk-lib/aws-certificatemanager";
import * as lambda from "aws-cdk-lib/aws-lambda";
import { KanbusCloud, KanbusCloudProps } from "../src";

const placeholderDirectory = mkdtempSync(join(tmpdir(), "kanbus-cloud-"));
writeFileSync(join(placeholderDirectory, "kanbus-api-lambda.zip"), "placeholder");

function build(overrides: Partial<KanbusCloudProps> = {}): { cloud: KanbusCloud; template: Template } {
  const stack = new Stack(new App(), "CloudStack", {
    env: { account: "111111111111", region: "us-east-1" },
  });
  const cloud = new KanbusCloud(stack, "Cloud", {
    environmentName: "production",
    archiveRetentionDays: 30,
    domainName: "boards.example.com",
    certificate: acm.Certificate.fromCertificateArn(
      stack,
      "Certificate",
      "arn:aws:acm:us-east-1:111111111111:certificate/example",
    ),
    tenants: { mode: "multi", operators: ["ops@example.com"] },
    identity: { signInDomainPrefix: "example-boards" },
    broker: { endpoint: "https://broker.lambda-url.us-east-1.on.aws/" },
    lambda: {
      code: lambda.Code.fromAsset(placeholderDirectory),
      sweeperCode: lambda.Code.fromAsset(placeholderDirectory),
    },
    ...overrides,
  });
  return { cloud, template: Template.fromStack(stack) };
}

test("creates a public PKCE-only app client and a user pool with no self sign-up", () => {
  const { template } = build();
  template.hasResourceProperties("AWS::Cognito::UserPool", {
    AdminCreateUserConfig: { AllowAdminCreateUserOnly: true },
  });
  template.hasResourceProperties("AWS::Cognito::UserPoolClient", {
    GenerateSecret: false,
    AllowedOAuthFlows: ["code"],
    EnableTokenRevocation: true,
    CallbackURLs: ["http://127.0.0.1:5182/oauth/callback", "https://boards.example.com/cli/callback"],
  });
});

test("publishes an unauthenticated discovery route and authorizes every other route", () => {
  const { template } = build();
  const routes = template.findResources("AWS::ApiGatewayV2::Route");
  const byKey = Object.values(routes).map((route) => ({
    key: route.Properties.RouteKey as string,
    authorization: route.Properties.AuthorizationType as string,
  }));
  const discovery = byKey.find((route) => route.key === "GET /.well-known/kanbus-cloud.json");
  assert.equal(discovery?.authorization, "NONE");
  for (const route of byKey.filter((route) => route !== discovery)) {
    assert.equal(route.authorization, "JWT", route.key);
  }
  assert.ok(byKey.some((route) => route.key === "GET /api/me"));
  assert.ok(byKey.some((route) => route.key === "POST /api/tenants"));
});

test("renders the discovery document and operators into the function environment", () => {
  const { template } = build();
  template.hasResourceProperties("AWS::Lambda::Function", {
    Environment: {
      Variables: Match.objectLike({
        KANBUS_OPERATORS: "ops@example.com",
        KANBUS_DISCOVERY_DOCUMENT: Match.anyValue(),
      }),
    },
  });
  const functions = Object.values(template.findResources("AWS::Lambda::Function"));
  const rendered = functions
    .map((resource) => (resource as any).Properties.Environment?.Variables?.KANBUS_DISCOVERY_DOCUMENT)
    .find((value) => value !== undefined);
  const parts: unknown[] = rendered["Fn::Join"][1];
  const document = JSON.parse(
    parts.map((part) => (typeof part === "string" ? part : "resolved-at-deploy")).join(""),
  );
  assert.equal(document.api_endpoint, "https://boards.example.com");
  assert.equal(document.remote_callback_uri, "https://boards.example.com/cli/callback");
  assert.equal(document.tenant_mode, "multi");
});

test("maps the custom domain to the user API and exposes the DNS target", () => {
  const { template } = build();
  template.hasResourceProperties("AWS::ApiGatewayV2::DomainName", {
    DomainName: "boards.example.com",
  });
  template.resourceCountIs("AWS::ApiGatewayV2::ApiMapping", 1);
  const outputs = Object.values(template.findOutputs("*")).map((output) => output.Value);
  assert.ok(outputs.includes("https://boards.example.com/.well-known/kanbus-cloud.json"));
});

test("single-tenant installs name their tenant and need no operators", () => {
  const { template } = build({ tenants: { mode: "single", tenant: "acme" } });
  const text = JSON.stringify(template.toJSON());
  assert.ok(text.includes("single"));
  assert.ok(!text.includes("KANBUS_OPERATORS"));
});

test("invalid deployment parameters are rejected", () => {
  assert.throws(() => build({ domainName: "Not A Domain" }), /domainName/);
  assert.throws(() => build({ tenants: { mode: "multi", operators: [] } }), /operator/);
  assert.throws(() => build({ tenants: { mode: "single", tenant: "Bad Tenant" } }), /tenant/);
  assert.throws(() => build({ broker: { endpoint: "http://broker.example.com" } }), /https/);
});
