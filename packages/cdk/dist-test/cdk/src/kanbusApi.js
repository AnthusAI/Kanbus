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
exports.KanbusApi = void 0;
const node_fs_1 = require("node:fs");
const node_path_1 = require("node:path");
const aws_cdk_lib_1 = require("aws-cdk-lib");
const apigatewayv2 = __importStar(require("aws-cdk-lib/aws-apigatewayv2"));
const authorizers = __importStar(require("aws-cdk-lib/aws-apigatewayv2-authorizers"));
const integrations = __importStar(require("aws-cdk-lib/aws-apigatewayv2-integrations"));
const dynamodb = __importStar(require("aws-cdk-lib/aws-dynamodb"));
const events = __importStar(require("aws-cdk-lib/aws-events"));
const eventTargets = __importStar(require("aws-cdk-lib/aws-events-targets"));
const iam = __importStar(require("aws-cdk-lib/aws-iam"));
const lambda = __importStar(require("aws-cdk-lib/aws-lambda"));
const logs = __importStar(require("aws-cdk-lib/aws-logs"));
const s3 = __importStar(require("aws-cdk-lib/aws-s3"));
const constructs_1 = require("constructs");
const ENVIRONMENT_NAME_PATTERN = /^[a-z][a-z0-9-]{0,31}$/;
const MINIMUM_MEMORY_MEGABYTES = 128;
const MAXIMUM_MEMORY_MEGABYTES = 3008;
const MAXIMUM_TIMEOUT_SECONDS = 30;
const DEFAULT_MEMORY_MEGABYTES = 512;
const DEFAULT_TIMEOUT_SECONDS = 15;
const SWEEPER_TIMEOUT_MINUTES = 5;
const SWEEPER_RESERVED_CONCURRENCY = 1;
const API_ROUTES = [
    {
        path: "/{tenant}/{project}/api/{proxy+}",
        methods: [
            apigatewayv2.HttpMethod.GET,
            apigatewayv2.HttpMethod.PUT,
            apigatewayv2.HttpMethod.POST,
            apigatewayv2.HttpMethod.PATCH,
            apigatewayv2.HttpMethod.DELETE,
        ],
    },
    { path: "/{tenant}/api/issues", methods: [apigatewayv2.HttpMethod.GET] },
];
const USER_ONLY_ROUTES = [
    { path: "/api/me", methods: [apigatewayv2.HttpMethod.GET] },
    { path: "/api/tenants", methods: [apigatewayv2.HttpMethod.POST] },
];
const DISCOVERY_ROUTE_PATH = "/.well-known/kanbus-cloud.json";
const INDEX_DEFINITIONS = [
    { indexName: "by_type", partitionKeyName: "type_scope" },
    { indexName: "by_status", partitionKeyName: "status_scope" },
    { indexName: "by_type_status", partitionKeyName: "type_status_scope" },
];
function resolveLambdaCode(override, zipFileName) {
    if (override) {
        return override;
    }
    const zipPath = (0, node_path_1.resolve)(__dirname, "..", "..", "assets", zipFileName);
    if (!(0, node_fs_1.existsSync)(zipPath)) {
        throw new Error(`The bundled Lambda package ${zipFileName} was not found at ${zipPath}. ` +
            "Install @kanbus/cdk from a Kanbus release tarball, which includes it.");
    }
    return lambda.Code.fromAsset(zipPath);
}
function validateProps(props) {
    if (!Number.isInteger(props.archiveRetentionDays) || props.archiveRetentionDays < 1) {
        throw new Error("archiveRetentionDays is required and must be a positive integer.");
    }
    if (!ENVIRONMENT_NAME_PATTERN.test(props.environmentName)) {
        throw new Error("environmentName must start with a lowercase letter and contain only lowercase letters, digits and hyphens (maximum 32 characters).");
    }
    const principals = props.servicePrincipals ?? [];
    if (!props.users && principals.length === 0) {
        throw new Error("KanbusApi requires at least one of users or servicePrincipals.");
    }
    const seenRoles = new Set();
    for (const principal of principals) {
        const validTenants = principal.tenants === "*" ||
            (Array.isArray(principal.tenants) &&
                principal.tenants.length > 0 &&
                principal.tenants.every((tenant) => tenant.length > 0));
        if (!validTenants) {
            throw new Error('Each service principal needs tenants of "*" or a non-empty list of tenant names.');
        }
        if (seenRoles.has(principal.role)) {
            throw new Error("A role may appear in servicePrincipals only once.");
        }
        seenRoles.add(principal.role);
    }
    if (props.users && (props.users.audiences.length === 0 || props.users.issuer.length === 0)) {
        throw new Error("users requires an issuer and at least one audience.");
    }
    const memorySize = props.lambda?.memorySize;
    if (memorySize !== undefined &&
        (memorySize < MINIMUM_MEMORY_MEGABYTES || memorySize > MAXIMUM_MEMORY_MEGABYTES)) {
        throw new Error(`lambda.memorySize must be between ${MINIMUM_MEMORY_MEGABYTES} and ${MAXIMUM_MEMORY_MEGABYTES} megabytes.`);
    }
    const timeout = props.lambda?.timeout;
    if (timeout !== undefined && timeout.toSeconds() > MAXIMUM_TIMEOUT_SECONDS) {
        throw new Error(`lambda.timeout must not exceed ${MAXIMUM_TIMEOUT_SECONDS} seconds, the HTTP API integration limit.`);
    }
}
/**
 * Deploys the Kanbus API service: a private versioned bucket, the catalog table,
 * the bundled Lambda and one or two HTTP APIs. It creates no stacks and no
 * cross-stack references, so it can live in an existing per-environment stack.
 */
class KanbusApi extends constructs_1.Construct {
    bucket;
    table;
    function;
    sweeperFunction;
    userApi;
    serviceApi;
    userApiUrl;
    serviceApiUrl;
    constructor(scope, id, props) {
        super(scope, id);
        validateProps(props);
        const removalPolicy = props.removalPolicy ?? aws_cdk_lib_1.RemovalPolicy.RETAIN;
        const bucket = this.createBucket(removalPolicy);
        const table = this.createTable(removalPolicy);
        const logGroup = new logs.LogGroup(this, "LogGroup", {
            retention: props.lambda?.logRetention ?? logs.RetentionDays.THREE_MONTHS,
            removalPolicy: aws_cdk_lib_1.RemovalPolicy.DESTROY,
        });
        const functionRole = this.createFunctionRole("FunctionRole", bucket, table, logGroup);
        const servicePrincipals = props.servicePrincipals ?? [];
        const environment = {
            KANBUS_BACKEND: "s3",
            KANBUS_OBJECT_BUCKET: bucket.bucketName,
            KANBUS_CATALOG_TABLE: table.tableName,
            KANBUS_ARCHIVE_RETENTION_DAYS: String(props.archiveRetentionDays),
        };
        const sweeperEnvironment = { ...environment };
        Object.assign(environment, props.environment ?? {});
        if (servicePrincipals.length > 0) {
            environment.KANBUS_SERVICE_PRINCIPALS = aws_cdk_lib_1.Stack.of(this).toJsonString(servicePrincipals.map((principal) => ({
                role_arn: principal.role.roleArn,
                tenants: principal.tenants,
                provision: principal.provision ?? false,
                delegate_actor: principal.delegateActor ?? false,
            })));
        }
        const kanbusFunction = new lambda.Function(this, "Function", {
            runtime: lambda.Runtime.PROVIDED_AL2023,
            architecture: lambda.Architecture.X86_64,
            handler: "bootstrap",
            code: resolveLambdaCode(props.lambda?.code, "kanbus-api-lambda.zip"),
            memorySize: props.lambda?.memorySize ?? DEFAULT_MEMORY_MEGABYTES,
            timeout: props.lambda?.timeout ?? aws_cdk_lib_1.Duration.seconds(DEFAULT_TIMEOUT_SECONDS),
            role: functionRole,
            logGroup,
            environment,
        });
        this.bucket = bucket;
        this.table = table;
        this.function = kanbusFunction;
        this.sweeperFunction = this.createSweeper(props, bucket, table, sweeperEnvironment);
        aws_cdk_lib_1.Tags.of(this).add("kanbus:environment", props.environmentName);
        if (props.users) {
            this.userApi = this.createApi("UserApi", `kanbus-${props.environmentName}-users`, kanbusFunction, new authorizers.HttpJwtAuthorizer("UserAuthorizer", props.users.issuer, {
                jwtAudience: props.users.audiences,
            }), USER_ONLY_ROUTES);
            if (props.publishDiscoveryDocument) {
                this.addDiscoveryRoute(this.userApi, kanbusFunction);
            }
            this.userApiUrl = this.userApi.apiEndpoint;
        }
        if (servicePrincipals.length > 0) {
            this.serviceApi = this.createApi("ServiceApi", `kanbus-${props.environmentName}-service`, kanbusFunction, new authorizers.HttpIamAuthorizer());
            this.serviceApiUrl = this.serviceApi.apiEndpoint;
            this.grantServiceInvoke(this.serviceApi, servicePrincipals);
        }
        if (props.createOutputs ?? true) {
            this.createOutputs(props.environmentName);
        }
    }
    createSweeper(props, bucket, table, environment) {
        const logGroup = new logs.LogGroup(this, "SweeperLogGroup", {
            retention: props.lambda?.logRetention ?? logs.RetentionDays.THREE_MONTHS,
            removalPolicy: aws_cdk_lib_1.RemovalPolicy.DESTROY,
        });
        const sweeperFunction = new lambda.Function(this, "SweeperFunction", {
            runtime: lambda.Runtime.PROVIDED_AL2023,
            architecture: lambda.Architecture.X86_64,
            handler: "bootstrap",
            code: resolveLambdaCode(props.lambda?.sweeperCode, "kanbus-api-sweeper.zip"),
            memorySize: props.lambda?.memorySize ?? DEFAULT_MEMORY_MEGABYTES,
            timeout: aws_cdk_lib_1.Duration.minutes(SWEEPER_TIMEOUT_MINUTES),
            reservedConcurrentExecutions: SWEEPER_RESERVED_CONCURRENCY,
            role: this.createFunctionRole("SweeperRole", bucket, table, logGroup),
            logGroup,
            environment,
        });
        new events.Rule(this, "SweepScheduleRule", {
            schedule: props.sweepSchedule ?? events.Schedule.rate(aws_cdk_lib_1.Duration.hours(1)),
            targets: [new eventTargets.LambdaFunction(sweeperFunction)],
        });
        return sweeperFunction;
    }
    createBucket(removalPolicy) {
        return new s3.Bucket(this, "Bucket", {
            blockPublicAccess: s3.BlockPublicAccess.BLOCK_ALL,
            encryption: s3.BucketEncryption.S3_MANAGED,
            enforceSSL: true,
            versioned: true,
            removalPolicy,
        });
    }
    createTable(removalPolicy) {
        const table = new dynamodb.Table(this, "Table", {
            partitionKey: { name: "scope", type: dynamodb.AttributeType.STRING },
            sortKey: { name: "path", type: dynamodb.AttributeType.STRING },
            billingMode: dynamodb.BillingMode.PAY_PER_REQUEST,
            pointInTimeRecoverySpecification: { pointInTimeRecoveryEnabled: true },
            removalPolicy,
        });
        for (const definition of INDEX_DEFINITIONS) {
            table.addGlobalSecondaryIndex({
                indexName: definition.indexName,
                partitionKey: { name: definition.partitionKeyName, type: dynamodb.AttributeType.STRING },
                sortKey: { name: "path", type: dynamodb.AttributeType.STRING },
                projectionType: dynamodb.ProjectionType.ALL,
            });
        }
        return table;
    }
    /**
     * The store keys objects as scope/path and _virtuus/scope/path, where scope is
     * tenant/project. A multi-tenant deployment cannot enumerate tenants at deploy
     * time, so object access covers the whole bucket, which this construct dedicates
     * to the service. The table is likewise granted whole, because DynamoDB
     * LeadingKeys conditions would need the tenant list. Tenant isolation is enforced
     * by the service from verified identity, and environments are isolated by
     * having separate buckets and tables.
     */
    createFunctionRole(id, bucket, table, logGroup) {
        const role = new iam.Role(this, id, {
            assumedBy: new iam.ServicePrincipal("lambda.amazonaws.com"),
        });
        role.addToPolicy(new iam.PolicyStatement({
            actions: ["logs:CreateLogStream", "logs:PutLogEvents"],
            resources: [logGroup.logGroupArn],
        }));
        role.addToPolicy(new iam.PolicyStatement({
            actions: ["s3:ListBucket"],
            resources: [bucket.bucketArn],
        }));
        role.addToPolicy(new iam.PolicyStatement({
            actions: ["s3:GetObject", "s3:PutObject", "s3:DeleteObject"],
            resources: [bucket.arnForObjects("*")],
        }));
        role.addToPolicy(new iam.PolicyStatement({
            actions: ["dynamodb:GetItem", "dynamodb:PutItem", "dynamodb:DeleteItem", "dynamodb:Query"],
            resources: [
                table.tableArn,
                ...INDEX_DEFINITIONS.map((definition) => `${table.tableArn}/index/${definition.indexName}`),
            ],
        }));
        return role;
    }
    createApi(id, apiName, handler, authorizer, extraRoutes = []) {
        const api = new apigatewayv2.HttpApi(this, id, { apiName });
        const integration = new integrations.HttpLambdaIntegration(`${id}Integration`, handler);
        for (const { path, methods } of [...API_ROUTES, ...extraRoutes]) {
            for (const method of methods) {
                new apigatewayv2.HttpRoute(api, `${method}${path.replace(/[^A-Za-z0-9]/g, "")}`, {
                    httpApi: api,
                    routeKey: apigatewayv2.HttpRouteKey.with(path, method),
                    integration,
                    authorizer,
                });
            }
        }
        return api;
    }
    addDiscoveryRoute(api, handler) {
        new apigatewayv2.HttpRoute(api, "GetDiscoveryDocument", {
            httpApi: api,
            routeKey: apigatewayv2.HttpRouteKey.with(DISCOVERY_ROUTE_PATH, apigatewayv2.HttpMethod.GET),
            integration: new integrations.HttpLambdaIntegration("DiscoveryIntegration", handler),
        });
    }
    grantServiceInvoke(api, servicePrincipals) {
        const resources = API_ROUTES.flatMap(({ path, methods }) => methods.map((method) => api.arnForExecuteApi(method, path.replace("{proxy+}", "*").replace(/\{[a-z]+\}/g, "*"))));
        servicePrincipals.forEach((principal, index) => {
            new iam.Policy(this, `ServiceInvokePolicy${index}`, {
                statements: [new iam.PolicyStatement({ actions: ["execute-api:Invoke"], resources })],
                roles: [principal.role],
            });
        });
    }
    createOutputs(environmentName) {
        if (this.userApiUrl) {
            new aws_cdk_lib_1.CfnOutput(this, "UserApiUrl", {
                value: this.userApiUrl,
                description: `Kanbus user API URL for ${environmentName}`,
            });
        }
        if (this.serviceApiUrl) {
            new aws_cdk_lib_1.CfnOutput(this, "ServiceApiUrl", {
                value: this.serviceApiUrl,
                description: `Kanbus service API URL for ${environmentName}`,
            });
        }
    }
}
exports.KanbusApi = KanbusApi;
