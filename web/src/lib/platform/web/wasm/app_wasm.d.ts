/* tslint:disable */
/* eslint-disable */
/**
 * A `Result`, looking the same as one from a Tauri command.
 */
export type Outcome<T, E> = { status: "ok"; data: T } | { status: "error"; error: E };

/**
 * A single request against a saved journal. All timestamps are epoch milliseconds.
 */
export type Action = { type: "Open" } | { type: "Import"; file: string } | { type: "LinkQuestions"; links: QuestionLink[]; dismiss?: string[] } | ({ type: "Add" } & Entry) | ({ type: "Edit" } & Entry) | { type: "Delete"; id: string } | ({ type: "Create" } & Tracker) | ({ type: "Update" } & Tracker) | { type: "Remove"; tag: string } | { type: "SetupTimers" } | { type: "Answer"; tag: string; id: string; answers: Answer[] } | { type: "Survey"; tag: string; id: string; at: number; answers: Answer[] } | { type: "DiscardTimer"; tag: string; started: number } | { type: "Timer"; tag: string; at: number; id: string };

/**
 * The complete candidate state or an error with no state to commit.
 */
export type JournalView = { status: "Ready"; saved: string; active: string; history: string; entries: Entry[]; series: Series[]; spans: Span[]; report: Report } | { status: "Error"; message: string };

/**
 * What the app says about itself.
 */
export interface About {
    /**
     * The version, such as "0.1.0".
     */
    version: string;
}

export interface Answer {
    tag: string;
    value: string;
}

export interface Entry {
    id: string;
    at: number;
    text: string;
}

export interface Question {
    tag: string;
    prompt: string;
}

export interface QuestionLink {
    timer: string;
    tag: string;
}

export interface Report {
    added: number;
    trackers: number;
    duplicates: number;
    skipped: number;
    converted: number;
    variants: number;
    conflicts: number;
    unparsed: number;
    placeholders: number;
    locations: number;
    undated: number;
    empty: number;
    retained: string[];
    running: string[];
    nomie: boolean;
    surveys: string[];
    forms: string[];
    defaults: string[];
    suggestions: Suggestion[];
    questions: Question[];
}

export interface Series {
    tracker: Tracker;
    days: number[];
    counts: number[];
}

export interface Span {
    id: string;
    tag: string;
    start: number;
    end: number;
}

export interface Suggestion {
    link: QuestionLink;
    together: number;
    stops: number;
}

export interface Tracker {
    tag: string;
    label: string;
    emoji: string;
    kind: Kind;
    unit: string;
    min: number;
    max: number;
    step: number;
    preset?: number;
    picks: string[];
    board: string;
    mean: boolean;
    started: number;
    after?: Question[];
}

export type Kind = "Count" | "Number" | "Scale" | "Timer" | "Choice" | "Note";


/**
 * See `app_core::about`.
 */
export function about(): About;

/**
 * See `app_core::journal`.
 */
export function journal(saved: string, action: Action, days: Float64Array | number[]): JournalView;

/**
 * See `app_core::preview`.
 */
export function preview(saved: string, file: string, days: Float64Array | number[], progress: Function): JournalView;

/**
 * Runs once, when the module loads. Panics and logs go to the browser's console.
 */
export function start(): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly about: () => [number, number, number];
    readonly journal: (a: number, b: number, c: any, d: number, e: number) => [number, number, number];
    readonly preview: (a: number, b: number, c: number, d: number, e: number, f: number, g: any) => [number, number, number];
    readonly start: () => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
