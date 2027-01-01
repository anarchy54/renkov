// @ts-check
"use strict";

const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8", { ignoreBOM: true });

/** WebAssembly memory never shrinks, so a huge file costs a new instance. */
const MAX_IDLE_MEMORY = 16 * 1024 * 1024;

/**
 * @typedef {{ start: number, end: number, message: string, original: number }} Problem
 *   `start` and `end` are offsets in the formatted text, `original` is the start in the original one.
 * @typedef {{ start: number, end: number }} Range
 */

class Renkov {
  /** @param {BufferSource} bytes the contents of renkov.wasm */
  static async load(bytes) {
    return new Renkov(await WebAssembly.compile(bytes));
  }

  /** @param {WebAssembly.Module} module */
  constructor(module) {
    this.module = module;
    /** @type {any} */
    this.wasm = undefined;
  }

  /**
   * @param {string} text
   * @param {Record<string, string | number | boolean>} options
   * @param {Range} [range] format only the statements in this range
   * @returns {{ text: string, problems: Problem[] }}
   */
  format(text, options, range) {
    this.wasm ??= new WebAssembly.Instance(this.module).exports;
    const wasm = this.wasm;
    try {
      const input = encoder.encode(text);
      const settings = encoder.encode(
        Object.entries(options)
          .map(([k, v]) => `${k}=${v}`)
          .join("\n"),
      );
      const start = range ? encoder.encode(text.slice(0, range.start)).length : 0;
      const end = range ? encoder.encode(text.slice(0, range.end)).length : input.length;

      const inputPtr = this.write(input);
      const settingsPtr = this.write(settings);
      const out = wasm.format(inputPtr, input.length, settingsPtr, settings.length, start, end);
      wasm.dealloc(inputPtr, input.length);
      wasm.dealloc(settingsPtr, settings.length);

      const header = new DataView(wasm.memory.buffer, out, 12);
      const size = header.getUint32(0, true);
      const textLength = header.getUint32(4, true);
      const problemsLength = header.getUint32(8, true);
      const memory = new Uint8Array(wasm.memory.buffer);
      const formatted = decoder.decode(memory.subarray(out + 12, out + 12 + textLength));
      const formattedBytes = memory.slice(out + 12, out + 12 + (problemsLength ? textLength : 0));
      const report = decoder.decode(
        memory.subarray(out + 12 + textLength, out + 12 + textLength + problemsLength),
      );
      wasm.dealloc(out, size);

      const offset = (/** @type {string} */ bytes) =>
        decoder.decode(formattedBytes.subarray(0, Number(bytes))).length;
      const problems = report
        .split("\n")
        .filter(Boolean)
        .map((line) => {
          const [from, to, message, original] = line.split("\t");
          return {
            start: offset(from),
            end: offset(to),
            message,
            original: decoder.decode(input.subarray(0, Number(original))).length,
          };
        });
      if (wasm.memory.buffer.byteLength > MAX_IDLE_MEMORY) {
        this.wasm = undefined;
      }
      return { text: formatted, problems };
    } catch (e) {
      // The instance may be in any state after a trap.
      this.wasm = undefined;
      throw e;
    }
  }

  /** @param {Uint8Array} bytes */
  write(bytes) {
    const ptr = this.wasm.alloc(bytes.length);
    new Uint8Array(this.wasm.memory.buffer, ptr, bytes.length).set(bytes);
    return ptr;
  }
}

/**
 * The smallest replacement that turns `before` into `after`.
 * @param {string} before
 * @param {string} after
 */
function difference(before, after) {
  const max = Math.min(before.length, after.length);
  let start = 0;
  while (start < max && before.charCodeAt(start) === after.charCodeAt(start)) {
    start++;
  }
  let tail = 0;
  while (
    tail < max - start &&
    before.charCodeAt(before.length - 1 - tail) === after.charCodeAt(after.length - 1 - tail)
  ) {
    tail++;
  }
  // Do not cut a line break or a surrogate pair in half.
  while (start > 0 && /[\r\ud800-\udbff]/.test(before[start - 1])) {
    start--;
  }
  while (tail > 0 && /[\n\udc00-\udfff]/.test(before[before.length - tail])) {
    tail--;
  }
  return { start, end: before.length - tail, text: after.slice(start, after.length - tail) };
}

module.exports = { Renkov, difference };
