export function serializeIssueQuery(query = {}) {
    const parameters = {};
    const types = Array.isArray(query.type) ? query.type.join(",") : query.type;
    if (types !== undefined)
        parameters.type = types;
    for (const name of ["status", "assignee", "label", "parent", "search", "sort", "cursor"]) {
        const value = query[name];
        if (value !== undefined)
            parameters[name] = value;
    }
    if (query.limit !== undefined)
        parameters.limit = String(query.limit);
    if (query.fields !== undefined && query.fields.length > 0) {
        parameters.fields = JSON.stringify(query.fields);
    }
    return parameters;
}
export function encodeQueryString(parameters) {
    const entries = Object.entries(parameters);
    if (entries.length === 0)
        return "";
    const search = new URLSearchParams(entries);
    return `?${search.toString()}`;
}
