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
const events = __importStar(require("aws-cdk-lib/aws-events"));
const iam = __importStar(require("aws-cdk-lib/aws-iam"));
const lambda = __importStar(require("aws-cdk-lib/aws-lambda"));
const src_1 = require("../src");
const placeholderDirectory = (0, node_fs_1.mkdtempSync)((0, node_path_1.join)((0, node_os_1.tmpdir)(), "kanbus-cdk-"));
const placeholderZipPath = (0, node_path_1.join)(placeholderDirectory, "kanbus-api-lambda.zip");
(0, node_fs_1.writeFileSync)(placeholderZipPath, "placeholder");
function placeholderCode() {
    return lambda.Code.fromAsset(placeholderDirectory);
}
function buildStack(props, scope) {
    const stack = new aws_cdk_lib_1.Stack(scope ?? new aws_cdk_lib_1.App(), "TestStack");
    const construct = new src_1.KanbusApi(stack, "Kanbus", {
        environmentName: "development",
        archiveRetentionDays: 30,
        ...props,
        lambda: { code: placeholderCode(), sweeperCode: placeholderCode() },
    });
    return { stack, construct, template: assertions_1.Template.fromStack(stack) };
}
const userConfiguration = {
    issuer: "https://cognito-idp.us-east-1.amazonaws.com/us-east-1_example",
    audiences: ["browser-client"],
};
function serviceRole(stack, id) {
    return new iam.Role(stack, id, {
        assumedBy: new iam.ServicePrincipal("ecs-tasks.amazonaws.com"),
    });
}
function buildWithServiceRoles(entries) {
    const app = new aws_cdk_lib_1.App();
    const stack = new aws_cdk_lib_1.Stack(app, "KanbusStack");
    const rolesStack = stack;
    const roles = [serviceRole(stack, "RoleOne"), serviceRole(stack, "RoleTwo")];
    const construct = new src_1.KanbusApi(stack, "Kanbus", {
        environmentName: "production",
        archiveRetentionDays: 30,
        servicePrincipals: entries(roles),
        lambda: { code: placeholderCode(), sweeperCode: placeholderCode() },
    });
    return { app, rolesStack, stack, construct, roles, template: assertions_1.Template.fromStack(stack) };
}
(0, node_test_1.test)("bucket is private, encrypted, TLS only, versioned and retained", () => {
    const { template } = buildStack({ users: userConfiguration });
    template.hasResourceProperties("AWS::S3::Bucket", {
        VersioningConfiguration: { Status: "Enabled" },
        PublicAccessBlockConfiguration: {
            BlockPublicAcls: true,
            BlockPublicPolicy: true,
            IgnorePublicAcls: true,
            RestrictPublicBuckets: true,
        },
        BucketEncryption: {
            ServerSideEncryptionConfiguration: [
                { ServerSideEncryptionByDefault: { SSEAlgorithm: "AES256" } },
            ],
        },
    });
    template.hasResource("AWS::S3::Bucket", {
        DeletionPolicy: "Retain",
        UpdateReplacePolicy: "Retain",
    });
    template.hasResourceProperties("AWS::S3::BucketPolicy", {
        PolicyDocument: {
            Statement: assertions_1.Match.arrayWith([
                assertions_1.Match.objectLike({
                    Effect: "Deny",
                    Action: "s3:*",
                    Condition: { Bool: { "aws:SecureTransport": "false" } },
                }),
            ]),
        },
    });
});
(0, node_test_1.test)("table matches the contract with three global secondary indexes", () => {
    const { template } = buildStack({ users: userConfiguration });
    template.hasResourceProperties("AWS::DynamoDB::Table", {
        BillingMode: "PAY_PER_REQUEST",
        KeySchema: [
            { AttributeName: "scope", KeyType: "HASH" },
            { AttributeName: "path", KeyType: "RANGE" },
        ],
        PointInTimeRecoverySpecification: { PointInTimeRecoveryEnabled: true },
        GlobalSecondaryIndexes: [
            indexExpectation("by_type", "type_scope"),
            indexExpectation("by_status", "status_scope"),
            indexExpectation("by_type_status", "type_status_scope"),
        ],
    });
    template.hasResource("AWS::DynamoDB::Table", {
        DeletionPolicy: "Retain",
        UpdateReplacePolicy: "Retain",
    });
});
function indexExpectation(indexName, partitionKey) {
    return {
        IndexName: indexName,
        KeySchema: [
            { AttributeName: partitionKey, KeyType: "HASH" },
            { AttributeName: "path", KeyType: "RANGE" },
        ],
        Projection: { ProjectionType: "ALL" },
    };
}
(0, node_test_1.test)("removal policy can be overridden for both stateful resources", () => {
    const { template } = buildStack({
        users: userConfiguration,
        removalPolicy: aws_cdk_lib_1.RemovalPolicy.DESTROY,
    });
    template.hasResource("AWS::S3::Bucket", { DeletionPolicy: "Delete" });
    template.hasResource("AWS::DynamoDB::Table", { DeletionPolicy: "Delete" });
});
(0, node_test_1.test)("lambda runs the bundled bootstrap with the required environment", () => {
    const { template } = buildStack({ users: userConfiguration });
    template.hasResourceProperties("AWS::Lambda::Function", {
        Runtime: "provided.al2023",
        Handler: "bootstrap",
        Architectures: ["x86_64"],
        FunctionName: assertions_1.Match.absent(),
        MemorySize: 512,
        Timeout: 15,
        Environment: {
            Variables: {
                KANBUS_BACKEND: "s3",
                KANBUS_OBJECT_BUCKET: assertions_1.Match.anyValue(),
                KANBUS_CATALOG_TABLE: assertions_1.Match.anyValue(),
                KANBUS_ARCHIVE_RETENTION_DAYS: "30",
            },
        },
    });
    template.hasResourceProperties("AWS::Logs::LogGroup", { RetentionInDays: 90 });
});
(0, node_test_1.test)("lambda settings are bounded and overridable", () => {
    const stack = new aws_cdk_lib_1.Stack(new aws_cdk_lib_1.App(), "Bounded");
    new src_1.KanbusApi(stack, "Kanbus", {
        environmentName: "staging",
        archiveRetentionDays: 30,
        users: userConfiguration,
        lambda: {
            code: placeholderCode(),
            sweeperCode: placeholderCode(),
            memorySize: 1024,
            timeout: aws_cdk_lib_1.Duration.seconds(25),
        },
    });
    assertions_1.Template.fromStack(stack).hasResourceProperties("AWS::Lambda::Function", {
        MemorySize: 1024,
        Timeout: 25,
    });
    for (const invalid of [{ memorySize: 64 }, { timeout: aws_cdk_lib_1.Duration.seconds(31) }]) {
        strict_1.default.throws(() => new src_1.KanbusApi(new aws_cdk_lib_1.Stack(new aws_cdk_lib_1.App(), "Invalid"), "Kanbus", {
            environmentName: "staging",
            archiveRetentionDays: 30,
            users: userConfiguration,
            lambda: { code: placeholderCode(), ...invalid },
        }), /lambda\./);
    }
});
(0, node_test_1.test)("lambda role has least privilege on the bucket, table and log group", () => {
    const { template } = buildStack({ users: userConfiguration });
    template.resourceCountIs("AWS::IAM::Role", 2);
    template.hasResourceProperties("AWS::IAM::Role", {
        ManagedPolicyArns: assertions_1.Match.absent(),
    });
    const policies = template.findResources("AWS::IAM::Policy");
    const apiPolicies = Object.entries(policies).filter(([logicalId]) => logicalId.startsWith("KanbusFunctionRole"));
    strict_1.default.equal(apiPolicies.length, 1);
    const statements = apiPolicies.flatMap(([, policy]) => policy.Properties.PolicyDocument.Statement);
    const actionsOf = (statement) => [].concat(statement.Action);
    const allActions = statements.flatMap(actionsOf).sort();
    strict_1.default.deepEqual(allActions, [
        "dynamodb:DeleteItem",
        "dynamodb:GetItem",
        "dynamodb:PutItem",
        "dynamodb:Query",
        "logs:CreateLogStream",
        "logs:PutLogEvents",
        "s3:DeleteObject",
        "s3:GetObject",
        "s3:ListBucket",
        "s3:PutObject",
    ]);
    for (const statement of statements) {
        strict_1.default.equal(statement.Effect, "Allow");
        strict_1.default.notEqual(JSON.stringify(statement.Resource), '"*"');
        strict_1.default.ok(!actionsOf(statement).some((action) => action.endsWith("*")));
    }
    const tableStatement = statements.find((statement) => actionsOf(statement).includes("dynamodb:Query"));
    strict_1.default.equal(tableStatement.Resource.length, 4);
    const objectStatement = statements.find((statement) => actionsOf(statement).includes("s3:PutObject"));
    strict_1.default.deepEqual(actionsOf(objectStatement).sort(), [
        "s3:DeleteObject",
        "s3:GetObject",
        "s3:PutObject",
    ]);
});
(0, node_test_1.test)("users only creates the JWT api with the contract routes", () => {
    const { construct, template } = buildStack({ users: userConfiguration });
    strict_1.default.ok(construct.userApi);
    strict_1.default.equal(construct.serviceApi, undefined);
    template.resourceCountIs("AWS::ApiGatewayV2::Api", 1);
    template.hasResourceProperties("AWS::ApiGatewayV2::Authorizer", {
        AuthorizerType: "JWT",
        JwtConfiguration: {
            Issuer: userConfiguration.issuer,
            Audience: userConfiguration.audiences,
        },
    });
    const routeKeys = Object.values(template.findResources("AWS::ApiGatewayV2::Route"))
        .map((route) => route.Properties.RouteKey)
        .sort();
    strict_1.default.deepEqual(routeKeys, [...expectedRouteKeys(), "GET /api/me", "POST /api/tenants"].sort());
    template.allResourcesProperties("AWS::ApiGatewayV2::Route", {
        AuthorizationType: "JWT",
    });
});
function expectedRouteKeys() {
    const methods = ["DELETE", "GET", "PATCH", "POST", "PUT"];
    return [
        ...methods.map((method) => `${method} /{tenant}/{project}/api/{proxy+}`),
        "GET /{tenant}/api/issues",
    ].sort();
}
(0, node_test_1.test)("service principals create an AWS_IAM api and no user api", () => {
    const { construct, template } = buildWithServiceRoles((roles) => [
        { role: roles[0], tenants: "*" },
    ]);
    strict_1.default.equal(construct.userApi, undefined);
    strict_1.default.ok(construct.serviceApi);
    template.resourceCountIs("AWS::ApiGatewayV2::Api", 1);
    template.resourceCountIs("AWS::ApiGatewayV2::Authorizer", 0);
    template.allResourcesProperties("AWS::ApiGatewayV2::Route", {
        AuthorizationType: "AWS_IAM",
    });
    const routeKeys = Object.values(template.findResources("AWS::ApiGatewayV2::Route"))
        .map((route) => route.Properties.RouteKey)
        .sort();
    strict_1.default.deepEqual(routeKeys, expectedRouteKeys());
});
(0, node_test_1.test)("only the given roles receive execute-api:Invoke on the service api", () => {
    const { stack, roles, template } = buildWithServiceRoles((all) => [
        { role: all[0], tenants: "*" },
    ]);
    const policies = Object.values(template.findResources("AWS::IAM::Policy")).filter((policy) => JSON.stringify(policy.Properties.PolicyDocument).includes("execute-api:Invoke"));
    strict_1.default.equal(policies.length, 1);
    const attached = policies[0].Properties.Roles;
    strict_1.default.equal(attached.length, 1);
    strict_1.default.deepEqual(attached, [stack.resolve(roles[0].roleName)]);
    strict_1.default.equal(JSON.stringify(attached).includes("RoleTwo"), false);
    for (const policy of policies) {
        for (const statement of policy.Properties.PolicyDocument.Statement) {
            strict_1.default.equal(statement.Action, "execute-api:Invoke");
            strict_1.default.ok(JSON.stringify(statement.Resource).includes("ServiceApi"));
            strict_1.default.notEqual(JSON.stringify(statement.Resource), '"*"');
        }
    }
});
(0, node_test_1.test)("a role in another stack does not create a dependency cycle", () => {
    const app = new aws_cdk_lib_1.App();
    const rolesStack = new aws_cdk_lib_1.Stack(app, "RolesStack");
    const stack = new aws_cdk_lib_1.Stack(app, "KanbusStack");
    new src_1.KanbusApi(stack, "Kanbus", {
        environmentName: "production",
        archiveRetentionDays: 30,
        servicePrincipals: [{ role: serviceRole(rolesStack, "Role"), tenants: ["acme"] }],
        lambda: { code: placeholderCode(), sweeperCode: placeholderCode() },
    });
    const assembly = app.synth();
    strict_1.default.ok(assembly.getStackByName(stack.stackName));
    strict_1.default.ok(assembly.getStackByName(rolesStack.stackName));
});
(0, node_test_1.test)("KANBUS_SERVICE_PRINCIPALS renders wildcard and list tenants", () => {
    const { stack, template } = buildWithServiceRoles((roles) => [
        { role: roles[0], tenants: "*", provision: false, delegateActor: true },
        { role: roles[1], tenants: ["acme", "globex"] },
    ]);
    const functions = Object.values(template.findResources("AWS::Lambda::Function"));
    const variable = functions[0].Properties.Environment.Variables
        .KANBUS_SERVICE_PRINCIPALS;
    const pieces = stack.resolve(variable)["Fn::Join"][1];
    const rendered = pieces.map((piece) => (typeof piece === "string" ? piece : "ROLE_ARN")).join("");
    strict_1.default.deepEqual(JSON.parse(rendered), [
        { role_arn: "ROLE_ARN", tenants: "*", provision: false, delegate_actor: true },
        { role_arn: "ROLE_ARN", tenants: ["acme", "globex"], provision: false, delegate_actor: false },
    ]);
    strict_1.default.equal(pieces.filter((piece) => typeof piece !== "string").length, 2);
});
(0, node_test_1.test)("KANBUS_SERVICE_PRINCIPALS is absent when no service principals are given", () => {
    const { template } = buildStack({ users: userConfiguration });
    template.hasResourceProperties("AWS::Lambda::Function", {
        Environment: {
            Variables: { KANBUS_SERVICE_PRINCIPALS: assertions_1.Match.absent() },
        },
    });
});
(0, node_test_1.test)("lambda invoke permissions reference only the created apis", () => {
    const stack = new aws_cdk_lib_1.Stack(new aws_cdk_lib_1.App(), "BothApis");
    new src_1.KanbusApi(stack, "Kanbus", {
        environmentName: "development",
        archiveRetentionDays: 30,
        users: userConfiguration,
        servicePrincipals: [{ role: serviceRole(stack, "Caller"), tenants: "*" }],
        lambda: { code: placeholderCode(), sweeperCode: placeholderCode() },
    });
    const template = assertions_1.Template.fromStack(stack);
    const permissions = Object.values(template.findResources("AWS::Lambda::Permission")).filter((permission) => permission.Properties.Principal === "apigateway.amazonaws.com");
    strict_1.default.equal(permissions.length, 14);
    const apiLogicalIds = Object.keys(template.findResources("AWS::ApiGatewayV2::Api"));
    strict_1.default.equal(apiLogicalIds.length, 2);
    for (const permission of permissions) {
        const properties = permission.Properties;
        strict_1.default.equal(properties.Action, "lambda:InvokeFunction");
        strict_1.default.equal(properties.Principal, "apigateway.amazonaws.com");
        const referencedApis = apiLogicalIds.filter((logicalId) => JSON.stringify(properties.SourceArn).includes(logicalId));
        strict_1.default.equal(referencedApis.length, 1);
    }
    const otherInvocations = Object.values(template.findResources("AWS::IAM::Policy")).filter((policy) => JSON.stringify(policy).includes("lambda:InvokeFunction"));
    strict_1.default.equal(otherInvocations.length, 0);
});
(0, node_test_1.test)("physical names are generated or environment qualified and distinct", () => {
    const app = new aws_cdk_lib_1.App();
    const stack = new aws_cdk_lib_1.Stack(app, "Shared");
    for (const environmentName of ["staging", "production"]) {
        const role = serviceRole(stack, `Role-${environmentName}`);
        new src_1.KanbusApi(stack, `Kanbus-${environmentName}`, {
            environmentName,
            archiveRetentionDays: 30,
            users: userConfiguration,
            servicePrincipals: [{ role, tenants: "*" }],
            lambda: { code: placeholderCode(), sweeperCode: placeholderCode() },
        });
    }
    const template = assertions_1.Template.fromStack(stack);
    template.allResourcesProperties("AWS::DynamoDB::Table", { TableName: assertions_1.Match.absent() });
    template.allResourcesProperties("AWS::Lambda::Function", { FunctionName: assertions_1.Match.absent() });
    template.allResourcesProperties("AWS::S3::Bucket", { BucketName: assertions_1.Match.absent() });
    const apiNames = Object.values(template.findResources("AWS::ApiGatewayV2::Api"))
        .map((api) => api.Properties.Name)
        .sort();
    strict_1.default.deepEqual(apiNames, [
        "kanbus-production-service",
        "kanbus-production-users",
        "kanbus-staging-service",
        "kanbus-staging-users",
    ]);
    strict_1.default.equal(new Set(apiNames).size, apiNames.length);
});
(0, node_test_1.test)("construct inside an existing stack with caller lambda and role synthesizes", () => {
    const app = new aws_cdk_lib_1.App();
    const stack = new aws_cdk_lib_1.Stack(app, "ChatticusProduction");
    const callerRole = new iam.Role(stack, "CallerRole", {
        assumedBy: new iam.ServicePrincipal("lambda.amazonaws.com"),
    });
    const kanbus = new src_1.KanbusApi(stack, "Kanbus", {
        environmentName: "production",
        archiveRetentionDays: 30,
        servicePrincipals: [{ role: callerRole, tenants: "*", delegateActor: true }],
        lambda: { code: placeholderCode(), sweeperCode: placeholderCode() },
    });
    new lambda.Function(stack, "Caller", {
        runtime: lambda.Runtime.NODEJS_20_X,
        handler: "index.handler",
        code: lambda.Code.fromInline("exports.handler = async () => ({});"),
        role: callerRole,
        environment: { KANBUS_SERVICE_API_URL: kanbus.serviceApiUrl },
    });
    const assembly = app.synth();
    const template = assertions_1.Template.fromStack(stack);
    const caller = Object.values(template.findResources("AWS::Lambda::Function")).find((candidate) => JSON.stringify(candidate).includes("KANBUS_SERVICE_API_URL"));
    strict_1.default.ok(caller.Properties.Environment.Variables.KANBUS_SERVICE_API_URL);
    strict_1.default.equal(assembly.stacks.length, 1);
    const json = template.toJSON();
    strict_1.default.equal(JSON.stringify(json).includes("Fn::ImportValue"), false);
    strict_1.default.equal(JSON.stringify(json).includes("AWS::CloudFormation::Stack"), false);
    for (const output of Object.values(json.Outputs ?? {})) {
        strict_1.default.equal(output.Export, undefined);
    }
});
(0, node_test_1.test)("outputs can be disabled", () => {
    const { template } = buildStack({ users: userConfiguration, createOutputs: false });
    strict_1.default.equal(template.toJSON().Outputs, undefined);
});
(0, node_test_1.test)("exposes resources, endpoints and outputs", () => {
    const { construct, template } = buildWithServiceRoles((roles) => [
        { role: roles[0], tenants: "*" },
    ]);
    strict_1.default.ok(construct.bucket);
    strict_1.default.ok(construct.table);
    strict_1.default.ok(construct.function);
    strict_1.default.ok(construct.serviceApiUrl);
    strict_1.default.equal(construct.userApiUrl, undefined);
    const outputs = template.toJSON().Outputs;
    const outputKeys = Object.keys(outputs);
    strict_1.default.equal(outputKeys.length, 1);
    strict_1.default.match(outputKeys[0], /^KanbusServiceApiUrl/);
    strict_1.default.match(outputs[outputKeys[0]].Description, /production/);
});
(0, node_test_1.test)("omitting both users and servicePrincipals throws", () => {
    strict_1.default.throws(() => new src_1.KanbusApi(new aws_cdk_lib_1.Stack(new aws_cdk_lib_1.App(), "Empty"), "Kanbus", {
        environmentName: "development",
        archiveRetentionDays: 30,
        lambda: { code: placeholderCode(), sweeperCode: placeholderCode() },
    }), /at least one of users or servicePrincipals/);
    strict_1.default.throws(() => new src_1.KanbusApi(new aws_cdk_lib_1.Stack(new aws_cdk_lib_1.App(), "EmptyList"), "Kanbus", {
        environmentName: "development",
        archiveRetentionDays: 30,
        servicePrincipals: [],
        lambda: { code: placeholderCode(), sweeperCode: placeholderCode() },
    }), /at least one of users or servicePrincipals/);
});
(0, node_test_1.test)("invalid environment names and tenants are rejected", () => {
    strict_1.default.throws(() => buildStack({ environmentName: "Prod_1", users: userConfiguration }), /environmentName/);
    const role = serviceRole(new aws_cdk_lib_1.Stack(new aws_cdk_lib_1.App(), "Roles"), "Role");
    strict_1.default.throws(() => buildStack({ servicePrincipals: [{ role, tenants: [] }] }), /tenants/);
    strict_1.default.throws(() => buildStack({
        servicePrincipals: [
            { role, tenants: "*" },
            { role, tenants: "*" },
        ],
    }), /only once/);
});
(0, node_test_1.test)("the default bundled zip is required when no code override is given", () => {
    strict_1.default.throws(() => new src_1.KanbusApi(new aws_cdk_lib_1.Stack(new aws_cdk_lib_1.App(), "NoZip"), "Kanbus", {
        environmentName: "development",
        archiveRetentionDays: 30,
        users: userConfiguration,
    }), /kanbus-api-lambda\.zip/);
});
(0, node_test_1.test)("sweeper function runs the bundled bootstrap with the data environment and no service principals", () => {
    const stack = new aws_cdk_lib_1.Stack(new aws_cdk_lib_1.App(), "Sweeper");
    new src_1.KanbusApi(stack, "Kanbus", {
        environmentName: "development",
        archiveRetentionDays: 45,
        servicePrincipals: [{ role: serviceRole(stack, "Caller"), tenants: "*" }],
        lambda: { code: placeholderCode(), sweeperCode: placeholderCode() },
    });
    const template = assertions_1.Template.fromStack(stack);
    const functions = Object.values(template.findResources("AWS::Lambda::Function"));
    strict_1.default.equal(functions.length, 2);
    const sweeper = functions.find((candidate) => JSON.stringify(candidate).includes("SweeperRole"));
    strict_1.default.equal(sweeper.Properties.Runtime, "provided.al2023");
    strict_1.default.equal(sweeper.Properties.Handler, "bootstrap");
    strict_1.default.deepEqual(sweeper.Properties.Architectures, ["x86_64"]);
    strict_1.default.equal(sweeper.Properties.Timeout, 300);
    strict_1.default.equal(sweeper.Properties.ReservedConcurrentExecutions, 1);
    strict_1.default.deepEqual(Object.keys(sweeper.Properties.Environment.Variables).sort(), [
        "KANBUS_ARCHIVE_RETENTION_DAYS",
        "KANBUS_BACKEND",
        "KANBUS_CATALOG_TABLE",
        "KANBUS_OBJECT_BUCKET",
    ]);
    strict_1.default.equal(sweeper.Properties.Environment.Variables.KANBUS_BACKEND, "s3");
    strict_1.default.equal(sweeper.Properties.Environment.Variables.KANBUS_ARCHIVE_RETENTION_DAYS, "45");
    template.hasResourceProperties("AWS::Lambda::Function", {
        ReservedConcurrentExecutions: assertions_1.Match.absent(),
        Environment: { Variables: { KANBUS_ARCHIVE_RETENTION_DAYS: "45" } },
    });
    template.resourceCountIs("AWS::Logs::LogGroup", 2);
});
(0, node_test_1.test)("sweeper role has the same data grants as the api role and nothing else", () => {
    const { template } = buildStack({ users: userConfiguration });
    const policies = Object.entries(template.findResources("AWS::IAM::Policy"));
    const statementsFor = (prefix) => policies
        .filter(([logicalId]) => logicalId.startsWith(prefix))
        .flatMap(([, policy]) => policy.Properties.PolicyDocument.Statement);
    const sweeperStatements = statementsFor("KanbusSweeperRole");
    const apiStatements = statementsFor("KanbusFunctionRole");
    const actionsOf = (statements) => statements.flatMap((statement) => [].concat(statement.Action)).sort();
    strict_1.default.deepEqual(actionsOf(sweeperStatements), actionsOf(apiStatements));
    strict_1.default.ok(actionsOf(sweeperStatements).includes("s3:DeleteObject"));
    strict_1.default.ok(actionsOf(sweeperStatements).includes("dynamodb:DeleteItem"));
    for (const statement of sweeperStatements) {
        strict_1.default.notEqual(JSON.stringify(statement.Resource), '"*"');
    }
});
(0, node_test_1.test)("an hourly schedule rule targets only the sweeper and no one else can invoke it", () => {
    const { template, construct } = buildStack({ users: userConfiguration });
    template.resourceCountIs("AWS::Events::Rule", 1);
    template.hasResourceProperties("AWS::Events::Rule", {
        ScheduleExpression: "rate(1 hour)",
        State: "ENABLED",
        Targets: [assertions_1.Match.objectLike({ Arn: assertions_1.Match.anyValue() })],
    });
    const rule = Object.values(template.findResources("AWS::Events::Rule"))[0];
    strict_1.default.equal(rule.Properties.Targets.length, 1);
    strict_1.default.ok(JSON.stringify(rule.Properties.Targets[0].Arn).includes("Sweeper"));
    const sweeperPermissions = Object.values(template.findResources("AWS::Lambda::Permission")).filter((permission) => JSON.stringify(permission.Properties.FunctionName).includes("Sweeper"));
    strict_1.default.equal(sweeperPermissions.length, 1);
    strict_1.default.equal(sweeperPermissions[0].Properties.Principal, "events.amazonaws.com");
    strict_1.default.ok(construct.sweeperFunction);
});
(0, node_test_1.test)("sweepSchedule overrides the default schedule", () => {
    const { template } = buildStack({
        users: userConfiguration,
        sweepSchedule: events.Schedule.rate(aws_cdk_lib_1.Duration.minutes(15)),
    });
    template.hasResourceProperties("AWS::Events::Rule", {
        ScheduleExpression: "rate(15 minutes)",
    });
});
(0, node_test_1.test)("archiveRetentionDays must be a positive integer", () => {
    for (const invalid of [0, -1, 1.5, Number.NaN, undefined]) {
        strict_1.default.throws(() => buildStack({ users: userConfiguration, archiveRetentionDays: invalid }), /archiveRetentionDays/);
    }
});
(0, node_test_1.test)("the bundled sweeper zip is required when no sweeper code override is given", () => {
    strict_1.default.throws(() => new src_1.KanbusApi(new aws_cdk_lib_1.Stack(new aws_cdk_lib_1.App(), "NoSweeperZip"), "Kanbus", {
        environmentName: "development",
        archiveRetentionDays: 30,
        users: userConfiguration,
        lambda: { code: placeholderCode() },
    }), /kanbus-api-sweeper\.zip/);
});
