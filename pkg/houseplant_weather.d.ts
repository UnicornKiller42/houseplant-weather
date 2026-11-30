/* tslint:disable */
/* eslint-disable */
/**
 * Forecast for the page, as JSON. Same days as `outlook`.
 */
export function forecast(name: string): string;
/**
 * One drink, as JSON for the page. Same mood and line as `brighten`.
 */
export function water(mood: string): string;
/**
 * Save a successful plant name in this browser and return the same JSON as `forecast`.
 * A blank name is not saved.
 */
export function remember(name: string): string;
/**
 * Forecast JSON for the plant name saved in this browser, or an empty string.
 */
export function recall(): string;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
  readonly memory: WebAssembly.Memory;
  readonly forecast: (a: number, b: number) => [number, number];
  readonly water: (a: number, b: number) => [number, number];
  readonly remember: (a: number, b: number) => [number, number];
  readonly recall: () => [number, number];
  readonly __wbindgen_malloc: (a: number, b: number) => number;
  readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
  readonly __wbindgen_exn_store: (a: number) => void;
  readonly __externref_table_alloc: () => number;
  readonly __wbindgen_export_4: WebAssembly.Table;
  readonly __wbindgen_free: (a: number, b: number, c: number) => void;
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
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
