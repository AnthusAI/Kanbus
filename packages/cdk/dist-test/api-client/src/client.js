import { KanbusApiError } from "./errors.js";
import { encodeQueryString, serializeIssueQuery } from "./query.js";
function segment(value) {
    return encodeURIComponent(value);
}
function writeHeaders(options, ifMatch) {
    const headers = { "X-Operation-Id": options.operationId };
    if (ifMatch !== undefined)
        headers["If-Match"] = ifMatch;
    if (options.actor !== undefined)
        headers["X-Kanbus-Actor"] = options.actor;
    return headers;
}
function withoutTrailingSlashes(value) {
    let end = value.length;
    while (end > 0 && value.charCodeAt(end - 1) === 47) {
        end -= 1;
    }
    return value.slice(0, end);
}
export class KanbusApiTransport {
    baseUrl;
    fetchImplementation;
    headerProvider;
    constructor(options) {
        this.baseUrl = withoutTrailingSlashes(options.baseUrl);
        this.fetchImplementation = options.fetch ?? ((input, init) => fetch(input, init));
        this.headerProvider = options.headers;
    }
    async send(specification) {
        const hostHeaders = this.headerProvider ? await this.headerProvider() : {};
        const headers = {
            accept: "application/json",
            ...hostHeaders,
            ...specification.headers,
        };
        const init = { method: specification.method, headers };
        if (specification.body !== undefined) {
            headers["content-type"] = "application/json";
            init.body = JSON.stringify(specification.body);
        }
        const url = `${this.baseUrl}${specification.path}${encodeQueryString(specification.query ?? {})}`;
        const response = await this.fetchImplementation(url, init);
        const text = await response.text();
        const parsed = text.length > 0 ? safeParse(text) : undefined;
        if (!response.ok)
            throw errorFromResponse(response.status, parsed);
        return parsed;
    }
}
function safeParse(text) {
    try {
        return JSON.parse(text);
    }
    catch {
        return undefined;
    }
}
function errorFromResponse(status, body) {
    const details = (typeof body === "object" && body !== null ? body : {});
    return new KanbusApiError({
        status,
        code: details.error ?? "unrecognized_error",
        message: details.message ?? `Request failed with status ${status}.`,
        cost: details.cost,
    });
}
export class BoardClient {
    transport;
    tenant;
    project;
    prefix;
    constructor(transport, tenant, project) {
        this.transport = transport;
        this.tenant = tenant;
        this.project = project;
        this.prefix = `/${segment(tenant)}/${segment(project)}/api`;
    }
    getConfig() {
        return this.transport.send({ method: "GET", path: `${this.prefix}/config` });
    }
    provision(options) {
        return this.transport.send({
            method: "PUT",
            path: `${this.prefix}/config`,
            headers: { "X-Operation-Id": options.operationId },
            body: options.configuration === undefined ? undefined : { configuration: options.configuration },
        });
    }
    listIssues(query = {}) {
        return this.transport.send({
            method: "GET",
            path: `${this.prefix}/issues`,
            query: serializeIssueQuery(query),
        });
    }
    getIssue(id) {
        return this.transport.send({ method: "GET", path: `${this.prefix}/issues/${segment(id)}` });
    }
    createIssue(input, options) {
        return this.transport.send({
            method: "POST",
            path: `${this.prefix}/issues`,
            headers: writeHeaders(options),
            body: input,
        });
    }
    updateIssue(id, patch, options) {
        return this.transport.send({
            method: "PATCH",
            path: `${this.prefix}/issues/${segment(id)}`,
            headers: writeHeaders(options, options.ifMatch),
            body: patch,
        });
    }
    deleteIssue(id, options) {
        return this.transport.send({
            method: "DELETE",
            path: `${this.prefix}/issues/${segment(id)}`,
            headers: writeHeaders(options, options.ifMatch),
        });
    }
    addComment(id, text, options) {
        return this.transport.send({
            method: "POST",
            path: `${this.prefix}/issues/${segment(id)}/comments`,
            headers: writeHeaders(options, options.ifMatch),
            body: { text },
        });
    }
    getEvents(id, query = {}) {
        const parameters = {};
        if (query.limit !== undefined) {
            parameters.limit = String(query.limit);
        }
        if (query.before !== undefined) {
            parameters.before = query.before;
        }
        return this.transport.send({
            method: "GET",
            path: `${this.prefix}/issues/${segment(id)}/events`,
            query: parameters,
        });
    }
    archive(options) {
        return this.transport.send({
            method: "POST",
            path: `${this.prefix}/board/archive`,
            headers: writeHeaders(options),
        });
    }
    restore(options) {
        return this.transport.send({
            method: "POST",
            path: `${this.prefix}/board/restore`,
            headers: writeHeaders(options),
        });
    }
    purge(options) {
        return this.transport.send({
            method: "DELETE",
            path: `${this.prefix}/board`,
            headers: writeHeaders(options),
        });
    }
}
export class KanbusApiClient {
    transport;
    constructor(options) {
        this.transport = new KanbusApiTransport(options);
    }
    board(tenant, project) {
        return new BoardClient(this.transport, tenant, project);
    }
    listAcrossBoards(tenant, projects, query = {}) {
        return this.transport.send({
            method: "GET",
            path: `/${segment(tenant)}/api/issues`,
            query: { projects: projects.join(","), ...serializeIssueQuery(query) },
        });
    }
}
export function createKanbusApiClient(options) {
    return new KanbusApiClient(options);
}
