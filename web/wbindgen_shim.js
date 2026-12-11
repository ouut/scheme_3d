// Compatibility shim bridging steel-core's wasm-bindgen imports with Macroquad's mq_js_bundle.js.
(function () {
  "use strict";

  const decoder = new TextDecoder("utf-8", { ignoreBOM: true, fatal: false });
  const externrefTable = new Array(128).fill(undefined);
  externrefTable.push(undefined, null, true, false);

  function decodeUtf8(ptr, len) {
    if (typeof wasm_memory === "undefined" || !wasm_memory) {
      return "<wasm_memory unavailable>";
    }
    return decoder.decode(new Uint8Array(wasm_memory.buffer, ptr >>> 0, len >>> 0));
  }

  const placeholderShim = new Proxy(
    {},
    {
      get(_target, prop) {
        if (typeof prop !== "string") return undefined;

        if (prop.startsWith("__wbg_getRandomValues_")) {
          return function (_arg0, ptr, len) {
            if (typeof wasm_memory !== "undefined" && wasm_memory && crypto && crypto.getRandomValues) {
              const view = new Uint8Array(wasm_memory.buffer, ptr >>> 0, len >>> 0);
              crypto.getRandomValues(view);
            }
          };
        }

        if (prop.startsWith("__wbg___wbindgen_throw_")) {
          return function (ptr, len) {
            throw new Error(decodeUtf8(ptr, len));
          };
        }

        if (prop === "__wbindgen_object_drop_ref" || prop === "__wbindgen_describe") {
          return function () {};
        }

        // Safe fallback for any additional wasm-bindgen helper symbols
        return function () {
          return 0;
        };
      },
    }
  );

  const externrefXformShim = {
    __wbindgen_externref_statics_end: function () {
      return externrefTable.length;
    },
    __wbindgen_externref_table_grow: function (delta) {
      const prev = externrefTable.length;
      for (let i = 0; i < (delta >>> 0); i++) {
        externrefTable.push(undefined);
      }
      return prev;
    },
    __wbindgen_externref_table_set_null: function (idx) {
      externrefTable[idx >>> 0] = undefined;
    },
  };

  if (typeof miniquad_add_plugin === "function") {
    miniquad_add_plugin({
      name: "scheme3d_wbindgen_shim",
      version: 1,
      register_plugin: function (importObject) {
        importObject.__wbindgen_placeholder__ = placeholderShim;
        importObject.__wbindgen_externref_xform__ = externrefXformShim;
        if (!importObject.env.scheme3d_js_console_log) {
          importObject.env.scheme3d_js_console_log = function (ptr, len) {
            console.log(decodeUtf8(ptr, len));
          };
        }
        if (!importObject.env.scheme3d_js_text_input_open) {
          importObject.env.scheme3d_js_text_input_open = function () {};
        }
        if (!importObject.env.scheme3d_js_text_input_close) {
          importObject.env.scheme3d_js_text_input_close = function () {};
        }
      },
    });
  }
})();
