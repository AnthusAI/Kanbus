export class KanbusApiError extends Error {
    status;
    code;
    cost;
    constructor(details) {
        super(details.message);
        this.name = "KanbusApiError";
        this.status = details.status;
        this.code = details.code;
        this.cost = details.cost;
    }
    get isRevisionConflict() {
        return this.code === "revision_conflict";
    }
}
