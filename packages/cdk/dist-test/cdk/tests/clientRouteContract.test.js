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
const client_1 = require("../../api-client/src/client");
const placeholderDirectory = (0, node_fs_1.mkdtempSync)((0, node_path_1.join)((0, node_os_1.tmpdir)(), "kanbus-cdk-contract-"));
(0, node_fs_1.writeFileSync)((0, node_path_1.join)(placeholderDirectory, "kanbus-api-lambda.zip"), "placeholder");
function synthesizeTemplate() {
    const stack = new aws_cdk_lib_1.Stack(new aws_cdk_lib_1.App(), "ContractStack");
    const serviceRole = new iam.Role(stack, "ServiceRole", {
        assumedBy: new iam.ServicePrincipal("lambda.amazonaws.com"),
    });
    new src_1.KanbusApi(stack, "Kanbus", {
        environmentName: "development",
        archiveRetentionDays: 30,
        users: { issuer: "https://issuer.example.com", audiences: ["audience"] },
        servicePrincipals: [{ role: serviceRole, tenants: "*" }],
        lambda: {
            code: lambda.Code.fromAsset(placeholderDirectory),
            sweeperCode: lambda.Code.fromAsset(placeholderDirectory),
        },
    });
    return assertions_1.Template.fromStack(stack);
}
async function recordEveryClientCall() {
    const calls = [];
    const client = (0, client_1.createKanbusApiClient)({
        baseUrl: "https://api.example.com",
        fetch: async (input, init) => {
            calls.push({ method: String(init?.method), path: new URL(input).pathname });
            return new Response("{}", { status: 200 });
        },
    });
    const board = client.board("acme", "web");
    const write = { operationId: "operation-1", actor: "tester" };
    const revisionWrite = { operationId: "operation-1", actor: "tester", ifMatch: "1" };
    await board.getConfig();
    await board.provision({ operationId: "operation-1" });
    await board.listIssues();
    await board.getIssue("issue-1");
    await board.createIssue({ title: "title" }, write);
    await board.updateIssue("issue-1", {}, revisionWrite);
    await board.deleteIssue("issue-1", revisionWrite);
    await board.addComment("issue-1", "text", revisionWrite);
    await board.getEvents("issue-1");
    await board.archive(write);
    await board.restore(write);
    await board.purge(write);
    await client.listAcrossBoards("acme", ["web", "api"]);
    return calls;
}
function patternFromTemplatePath(templatePath) {
    const source = templatePath
        .split("/")
        .map((part) => (part === "{proxy+}" ? ".+" : part.startsWith("{") ? "[^/]+" : part))
        .join("/");
    return new RegExp(`^${source}$`);
}
function routeKeysOfAllApis(template) {
    const routes = template.findResources("AWS::ApiGatewayV2::Route");
    return Object.values(routes).map((route) => String(route.Properties.RouteKey));
}
function matchesRouteKey(call, routeKey) {
    const [method, templatePath] = routeKey.split(" ");
    return method === call.method && patternFromTemplatePath(templatePath).test(call.path);
}
function invokeResourceSuffixes(template) {
    const policies = template.findResources("AWS::IAM::Policy");
    const suffixes = [];
    for (const policy of Object.values(policies)) {
        for (const statement of policy.Properties.PolicyDocument.Statement) {
            if (statement.Action !== "execute-api:Invoke")
                continue;
            for (const resource of statement.Resource) {
                const joined = JSON.stringify(resource);
                const stage = joined.match(/\/\*\\"?,?\\?"?\/?([A-Z]+\/[^"\\]*)/);
                const tail = [...joined.matchAll(/"\/\*\/([A-Z]+)(\/[^"]*)"/g)].pop();
                if (tail)
                    suffixes.push(`${tail[1]} ${tail[2]}`);
                else if (stage)
                    suffixes.push(stage[1].replace("/", " /"));
            }
        }
    }
    return suffixes;
}
(0, node_test_1.test)("every client call matches a route on both APIs", async () => {
    const template = synthesizeTemplate();
    const calls = await recordEveryClientCall();
    strict_1.default.ok(calls.length >= 13);
    const routeKeys = routeKeysOfAllApis(template);
    for (const call of calls) {
        const matching = routeKeys.filter((routeKey) => matchesRouteKey(call, routeKey));
        strict_1.default.equal(matching.length, 2, `${call.method} ${call.path} must be routed on the user API and the service API`);
    }
});
(0, node_test_1.test)("service invoke policy covers every client call", async () => {
    const template = synthesizeTemplate();
    const calls = await recordEveryClientCall();
    const suffixes = invokeResourceSuffixes(template);
    strict_1.default.ok(suffixes.length > 0);
    for (const call of calls) {
        const covered = suffixes.some((suffix) => {
            const [method, templatePath] = suffix.split(" ");
            const pattern = new RegExp(`^${templatePath.replace(/\*/g, "[^/]+").replace(/\[\^\/\]\+$/, ".+")}$`);
            return method === call.method && pattern.test(call.path);
        });
        strict_1.default.ok(covered, `${call.method} ${call.path} is not covered by the invoke policy`);
    }
});
