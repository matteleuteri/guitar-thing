/* tslint:disable */
/* eslint-disable */

export class HandScene {
    free(): void;
    [Symbol.dispose](): void;
    mesh_color(i: number): Float32Array;
    mesh_count(): number;
    mesh_indices(i: number): Uint32Array;
    mesh_name(i: number): string;
    mesh_normals(i: number): Float32Array;
    mesh_positions(i: number): Float32Array;
    constructor(chord_index: number);
}

export function chord_count(): number;

/**
 * JSON: array of 6 values, low E -> high e. null=muted, 0=open, n=fret.
 */
export function chord_frets_json(index: number): string;

export function chord_glb(index: number): Uint8Array;

export function chord_labels_json(index: number): string;

export function chord_name(index: number): string;

/**
 * Human-readable placement text (matches the original page's meta line).
 */
export function chord_placements_text(index: number): string;

export function chord_shape(index: number): string;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_handscene_free: (a: number, b: number) => void;
    readonly chord_count: () => number;
    readonly chord_frets_json: (a: number) => [number, number];
    readonly chord_glb: (a: number) => [number, number];
    readonly chord_labels_json: (a: number) => [number, number];
    readonly chord_name: (a: number) => [number, number];
    readonly chord_placements_text: (a: number) => [number, number];
    readonly chord_shape: (a: number) => [number, number];
    readonly handscene_mesh_color: (a: number, b: number) => [number, number];
    readonly handscene_mesh_count: (a: number) => number;
    readonly handscene_mesh_indices: (a: number, b: number) => [number, number];
    readonly handscene_mesh_name: (a: number, b: number) => [number, number];
    readonly handscene_mesh_normals: (a: number, b: number) => [number, number];
    readonly handscene_mesh_positions: (a: number, b: number) => [number, number];
    readonly handscene_new: (a: number) => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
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
