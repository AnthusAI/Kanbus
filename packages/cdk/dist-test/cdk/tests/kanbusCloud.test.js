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
var __importDefault = (this && this.__importDefault) || function (mod) {
    return (mod && mod.__esModule) ? mod : { "default": mod };
};
Object.defineProperty(exports, "__esModule", { value: true });
const strict_1 = __importDefault(require("node:assert/strict"));
const node_fs_1 = require("node:fs");
const node_os_1 = require("node:os");
const node_path_1 = require("node:path");
const node_test_1 = require("node:test");
const aws_cdk_lib_1 = require("aws-cdk-lib");
const assertions_1 = require("aws-cdk-lib/assertions");
const acm = __importStar(require("aws-cdk-lib/aws-certificatemanager"));
const lambda = __importStar(require("aws-cdk-lib/aws-lambda"));
const src_1 = require("../src");
const placeholderDirectory = (0, node_fs_1.mkdtempSync)((0, node_path_1.join)((0, node_os_1.tmpdir)(), "kanbus-cloud-"));
(0, node_fs_1.writeFileSync)((0, node_path_1.join)(placeholderDirectory, "kanbus-api-lambda.zip"), "placeholder");
function build(overrides = {}) {
    const stack = new aws_cdk_lib_1.Stack(new aws_cdk_lib_1.App(), "CloudStack", {
        env: { account: "111111111111", region: "us-east-1" },
    });
    const cloud = new src_1.KanbusCloud(stack, "Cloud", {
        environmentName: "production",
        archiveRetentionDays: 30,
        domainName: "boards.example.com",
        certificate: acm.Certificate.fromCertificateArn(stack, "Certificate", "arn:aws:acm:us-east-1:111111111111:certificate/example"),
        tenants: { mode: "multi", operators: ["ops@example.com"] },
        identity: { signInDomainPrefix: "example-boards" },
        broker: { endpoint: "https://broker.lambda-url.us-east-1.on.aws/" },
        lambda: {
            code: lambda.Code.fromAsset(placeholderDirectory),
            sweeperCode: lambda.Code.fromAsset(placeholderDirectory),
        },
        ...overrides,
    });
    return { cloud, template: assertions_1.Template.fromStack(stack) };
}
(0, node_test_1.test)("creates a public PKCE-only app client and a user pool with no self sign-up", () => {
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
(0, node_test_1.test)("publishes an unauthenticated discovery route and authorizes every other route", () => {
    const { template } = build();
    const routes = template.findResources("AWS::ApiGatewayV2::Route");
    const byKey = Object.values(routes).map((route) => ({
        key: route.Properties.RouteKey,
        authorization: route.Properties.AuthorizationType,
    }));
    const discovery = byKey.find((route) => route.key === "GET /.well-known/kanbus-cloud.json");
    strict_1.default.equal(discovery?.authorization, "NONE");
    for (const route of byKey.filter((route) => route !== discovery)) {
        strict_1.default.equal(route.authorization, "JWT", route.key);
    }
    strict_1.default.ok(byKey.some((route) => route.key === "GET /api/me"));
    strict_1.default.ok(byKey.some((route) => route.key === "POST /api/tenants"));
});
(0, node_test_1.test)("renders the discovery document and operators into the function environment", () => {
    const { template } = build();
    template.hasResourceProperties("AWS::Lambda::Function", {
        Environment: {
            Variables: assertions_1.Match.objectLike({
                KANBUS_OPERATORS: "ops@example.com",
                KANBUS_DISCOVERY_DOCUMENT: assertions_1.Match.anyValue(),
            }),
        },
    });
    const functions = Object.values(template.findResources("AWS::Lambda::Function"));
    const rendered = functions
        .map((resource) => resource.Properties.Environment?.Variables?.KANBUS_DISCOVERY_DOCUMENT)
        .find((value) => value !== undefined);
    const parts = rendered["Fn::Join"][1];
    const document = JSON.parse(parts.map((part) => (typeof part === "string" ? part : "resolved-at-deploy")).join(""));
    strict_1.default.equal(document.api_endpoint, "https://boards.example.com");
    strict_1.default.equal(document.remote_callback_uri, "https://boards.example.com/cli/callback");
    strict_1.default.equal(document.tenant_mode, "multi");
});
(0, node_test_1.test)("maps the custom domain to the user API and exposes the DNS target", () => {
    const { template } = build();
    template.hasResourceProperties("AWS::ApiGatewayV2::DomainName", {
        DomainName: "boards.example.com",
    });
    template.resourceCountIs("AWS::ApiGatewayV2::ApiMapping", 1);
    const outputs = Object.values(template.findOutputs("*")).map((output) => output.Value);
    strict_1.default.ok(outputs.includes("https://boards.example.com/.well-known/kanbus-cloud.json"));
});
(0, node_test_1.test)("single-tenant installs name their tenant and need no operators", () => {
    const { template } = build({ tenants: { mode: "single", tenant: "acme" } });
    const text = JSON.stringify(template.toJSON());
    strict_1.default.ok(text.includes("single"));
    strict_1.default.ok(!text.includes("KANBUS_OPERATORS"));
});
(0, node_test_1.test)("invalid deployment parameters are rejected", () => {
    strict_1.default.throws(() => build({ domainName: "Not A Domain" }), /domainName/);
    strict_1.default.throws(() => build({ tenants: { mode: "multi", operators: [] } }), /operator/);
    strict_1.default.throws(() => build({ tenants: { mode: "single", tenant: "Bad Tenant" } }), /tenant/);
    strict_1.default.throws(() => build({ broker: { endpoint: "http://broker.example.com" } }), /https/);
});
