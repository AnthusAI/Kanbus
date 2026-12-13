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
const iam = __importStar(require("aws-cdk-lib/aws-iam"));
const lambda = __importStar(require("aws-cdk-lib/aws-lambda"));
const src_1 = require("../src");
const placeholderDirectory = (0, node_fs_1.mkdtempSync)((0, node_path_1.join)((0, node_os_1.tmpdir)(), "kanbus-cdk-readme-"));
(0, node_fs_1.writeFileSync)((0, node_path_1.join)(placeholderDirectory, "kanbus-api-lambda.zip"), "placeholder");
const code = () => lambda.Code.fromAsset(placeholderDirectory);
(0, node_test_1.test)("Chatticus example: three environments, two service roles, no user api", () => {
    const app = new aws_cdk_lib_1.App();
    const applicationStack = new aws_cdk_lib_1.Stack(app, "ChatticusApplication");
    const controlPlaneRole = new iam.Role(applicationStack, "ControlPlaneRole", {
        assumedBy: new iam.ServicePrincipal("ecs-tasks.amazonaws.com"),
    });
    const reporterRole = new iam.Role(applicationStack, "ReporterRole", {
        assumedBy: new iam.ServicePrincipal("ecs-tasks.amazonaws.com"),
    });
    const stacks = ["development", "staging", "production"].map((environmentName) => {
        const stack = new aws_cdk_lib_1.Stack(app, `Kanbus-${environmentName}`);
        new src_1.KanbusApi(stack, "Kanbus", {
            environmentName,
            archiveRetentionDays: 30,
            servicePrincipals: [
                { role: controlPlaneRole, tenants: "*", provision: true, delegateActor: true },
                { role: reporterRole, tenants: ["chatticus"] },
            ],
            lambda: { code: code(), sweeperCode: code() },
        });
        return stack;
    });
    const assembly = app.synth();
    strict_1.default.equal(stacks.length, 3);
    for (const stack of stacks) {
        strict_1.default.ok(assembly.getStackByName(stack.stackName));
        const template = assertions_1.Template.fromStack(stack);
        template.resourceCountIs("AWS::ApiGatewayV2::Api", 1);
        template.resourceCountIs("AWS::ApiGatewayV2::Authorizer", 0);
    }
});
(0, node_test_1.test)("Single-board example: one board with users only", () => {
    const stack = new aws_cdk_lib_1.Stack(new aws_cdk_lib_1.App(), "ExampleBackend");
    const kanbus = new src_1.KanbusApi(stack, "Kanbus", {
        environmentName: "production",
        archiveRetentionDays: 30,
        users: {
            issuer: "https://cognito-idp.us-east-1.amazonaws.com/us-east-1_example",
            audiences: ["prospectus-browser-client"],
        },
        lambda: { code: code(), sweeperCode: code() },
    });
    const template = assertions_1.Template.fromStack(stack);
    template.resourceCountIs("AWS::ApiGatewayV2::Api", 1);
    template.resourceCountIs("AWS::ApiGatewayV2::Authorizer", 1);
    strict_1.default.ok(kanbus.userApiUrl);
    strict_1.default.equal(kanbus.serviceApi, undefined);
});
