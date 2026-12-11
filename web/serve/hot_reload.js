// Browser-side WebSocket + HTTP asset sync bridge for scheme_3d_serve.
(function () {
  "use strict";

  const encoder = new TextEncoder();
  const decoder = new TextDecoder("utf-8", { ignoreBOM: true, fatal: false });

  function setHud(state, text) {
    const dot = document.getElementById("s3d-dot");
    const status = document.getElementById("s3d-status");
    if (dot) {
      dot.className = state === "ok" ? "ok" : state === "err" ? "err" : "";
    }
    if (status) {
      status.textContent = text;
      status.title = text;
    }
  }

  function decodeWasmStr(ptr, len) {
    if (typeof wasm_memory === "undefined" || !wasm_memory || !len) return "";
    return decoder.decode(new Uint8Array(wasm_memory.buffer, ptr >>> 0, len >>> 0));
  }

  function withWasmBytes(bytes, fn) {
    const len = bytes.byteLength;
    const ptr = wasm_exports.scheme3d_alloc(len);
    try {
      if (len > 0) {
        new Uint8Array(wasm_memory.buffer, ptr >>> 0, len).set(bytes);
      }
      return fn(ptr, len);
    } finally {
      wasm_exports.scheme3d_dealloc(ptr, len);
    }
  }

  function pushEntry(entryFile) {
    const bytes = encoder.encode(entryFile);
    withWasmBytes(bytes, (ptr, len) => wasm_exports.scheme3d_web_set_entry(ptr, len));
  }

  function pushScm(path, sourceText) {
    const pathBytes = encoder.encode(path);
    const srcBytes = encoder.encode(sourceText);
    withWasmBytes(pathBytes, (pPtr, pLen) =>
      withWasmBytes(srcBytes, (sPtr, sLen) =>
        wasm_exports.scheme3d_web_set_scm(pPtr, pLen, sPtr, sLen)
      )
    );
  }

  function removeScm(path) {
    const pathBytes = encoder.encode(path);
    withWasmBytes(pathBytes, (pPtr, pLen) => wasm_exports.scheme3d_web_remove_scm(pPtr, pLen));
  }

  function pushAsset(path, uint8Array) {
    const pathBytes = encoder.encode(path);
    withWasmBytes(pathBytes, (pPtr, pLen) =>
      withWasmBytes(uint8Array, (dPtr, dLen) =>
        wasm_exports.scheme3d_web_set_asset(pPtr, pLen, dPtr, dLen)
      )
    );
  }

  function removeAsset(path) {
    const pathBytes = encoder.encode(path);
    withWasmBytes(pathBytes, (pPtr, pLen) => wasm_exports.scheme3d_web_remove_asset(pPtr, pLen));
  }

  function encodePathSegments(relPath) {
    return relPath.split("/").map(encodeURIComponent).join("/");
  }

  async function fetchTextFile(relPath) {
    const url = `./files/${encodePathSegments(relPath)}?t=${Date.now()}`;
    const res = await fetch(url, { cache: "no-store" });
    if (!res.ok) throw new Error(`HTTP ${res.status} fetching ${relPath}`);
    return await res.text();
  }

  async function fetchBinaryFile(relPath) {
    const url = `./files/${encodePathSegments(relPath)}?t=${Date.now()}`;
    const res = await fetch(url, { cache: "no-store" });
    if (!res.ok) throw new Error(`HTTP ${res.status} fetching ${relPath}`);
    return new Uint8Array(await res.arrayBuffer());
  }

  async function syncFullManifest(triggerReset) {
    setHud("pending", "Syncing project files...");
    const res = await fetch(`./api/manifest?t=${Date.now()}`, { cache: "no-store" });
    if (!res.ok) throw new Error(`Manifest request failed: HTTP ${res.status}`);
    const manifest = await res.json();

    pushEntry(manifest.entry_file || "main.scm");

    const scmPromises = (manifest.scm_files || []).map(async (p) => {
      const text = await fetchTextFile(p);
      pushScm(p, text);
    });
    const assetPromises = (manifest.asset_files || []).map(async (p) => {
      const data = await fetchBinaryFile(p);
      pushAsset(p, data);
    });
    await Promise.all([...scmPromises, ...assetPromises]);

    if (triggerReset) {
      wasm_exports.scheme3d_web_trigger_reset();
    } else {
      wasm_exports.scheme3d_web_trigger_reload();
    }
  }

  async function applyDelta(msg) {
    const tasks = [];
    for (const p of msg.removed_scm || []) {
      removeScm(p);
    }
    for (const p of msg.removed_assets || []) {
      removeAsset(p);
    }
    for (const p of msg.scm_changed || []) {
      tasks.push(fetchTextFile(p).then((text) => pushScm(p, text)));
    }
    for (const p of msg.assets_changed || []) {
      tasks.push(fetchBinaryFile(p).then((bytes) => pushAsset(p, bytes)));
    }
    if (tasks.length > 0) {
      await Promise.all(tasks);
    }
    wasm_exports.scheme3d_web_trigger_reload();
  }

  function connectWebSocket() {
    const proto = location.protocol === "https:" ? "wss:" : "ws:";
    const wsUrl = `${proto}//${location.host}/ws`;
    const ws = new WebSocket(wsUrl);

    ws.onopen = () => {
      setHud("ok", "Connected (hot-reload active)");
    };

    ws.onmessage = async (ev) => {
      try {
        const msg = JSON.parse(ev.data);
        if (msg.type === "reload") {
          setHud("pending", "Hot-reloading...");
          await applyDelta(msg);
        } else if (msg.type === "full_sync") {
          await syncFullManifest(false);
        }
      } catch (err) {
        console.error("[scheme_3d_serve] Hot-reload message failed:", err);
        setHud("err", String(err));
      }
    };

    ws.onclose = () => {
      setHud("pending", "Reconnecting to dev server...");
      setTimeout(connectWebSocket, 1000);
    };

    ws.onerror = () => {
      ws.close();
    };
  }

  async function startBridge() {
    const resetBtn = document.getElementById("s3d-reset");
    if (resetBtn) {
      resetBtn.addEventListener("click", () => {
        syncFullManifest(true).catch((err) => {
          console.error("[scheme_3d_serve] Hard reset failed:", err);
          setHud("err", String(err));
        });
      });
    }

    try {
      await syncFullManifest(false);
      connectWebSocket();
    } catch (err) {
      console.error("[scheme_3d_serve] Initial sync failed:", err);
      setHud("err", String(err));
      setTimeout(startBridge, 1500);
    }
  }

  function sendTextInputEvent(kindCode, text) {
    if (typeof wasm_exports === "undefined" || !wasm_exports.scheme3d_web_text_input_event) {
      return;
    }
    const bytes = encoder.encode(text || "");
    withWasmBytes(bytes, (ptr, len) => {
      wasm_exports.scheme3d_web_text_input_event(kindCode, ptr, len);
    });
  }

  let textBarWired = false;
  let isComposing = false;

  function focusCanvas() {
    const canvas = document.getElementById("glcanvas");
    if (canvas) canvas.focus();
  }

  function closeTextBarDom() {
    const bar = document.getElementById("s3d-text-bar");
    const input = document.getElementById("s3d-text-input");
    if (bar) {
      bar.classList.remove("open");
      bar.setAttribute("aria-hidden", "true");
    }
    if (input) input.blur();
    focusCanvas();
  }

  function wireTextBarDomOnce() {
    if (textBarWired) return;
    const input = document.getElementById("s3d-text-input");
    const sendBtn = document.getElementById("s3d-text-send");
    const cancelBtn = document.getElementById("s3d-text-cancel");
    if (!input) return;
    textBarWired = true;

    input.addEventListener("compositionstart", () => {
      isComposing = true;
    });
    input.addEventListener("compositionend", () => {
      isComposing = false;
      sendTextInputEvent(0, input.value);
    });
    input.addEventListener("input", () => {
      if (!isComposing) {
        sendTextInputEvent(0, input.value);
      }
    });

    const submit = () => {
      const value = input.value;
      closeTextBarDom();
      sendTextInputEvent(1, value);
    };
    const cancel = () => {
      const value = input.value;
      closeTextBarDom();
      sendTextInputEvent(2, value);
    };

    input.addEventListener("keydown", (ev) => {
      ev.stopPropagation();
      if (ev.key === "Enter" && !isComposing && !ev.isComposing) {
        ev.preventDefault();
        submit();
      } else if (ev.key === "Escape") {
        ev.preventDefault();
        cancel();
      }
    });
    input.addEventListener("keyup", (ev) => ev.stopPropagation());
    input.addEventListener("keypress", (ev) => ev.stopPropagation());

    if (sendBtn) sendBtn.addEventListener("click", submit);
    if (cancelBtn) cancelBtn.addEventListener("click", cancel);
  }

  function openTextBarDom(placeholder, initial) {
    wireTextBarDomOnce();
    const bar = document.getElementById("s3d-text-bar");
    const input = document.getElementById("s3d-text-input");
    if (!bar || !input) return;
    input.placeholder = placeholder || "";
    input.value = initial || "";
    bar.classList.add("open");
    bar.setAttribute("aria-hidden", "false");
    setTimeout(() => {
      input.focus();
      input.setSelectionRange(input.value.length, input.value.length);
    }, 0);
  }

  if (typeof miniquad_add_plugin === "function") {
    miniquad_add_plugin({
      name: "scheme3d_hot_reload",
      version: 1,
      register_plugin: function (importObject) {
        importObject.env.scheme3d_js_console_log = function (ptr, len) {
          console.log(decodeWasmStr(ptr, len));
        };
        importObject.env.scheme3d_js_text_input_open = function (phPtr, phLen, initPtr, initLen) {
          openTextBarDom(decodeWasmStr(phPtr, phLen), decodeWasmStr(initPtr, initLen));
        };
        importObject.env.scheme3d_js_text_input_close = function () {
          closeTextBarDom();
        };
        importObject.env.scheme3d_js_report_status = function (ok, ptr, len) {
          const msg = decodeWasmStr(ptr, len);
          setHud(ok ? "ok" : "err", msg || (ok ? "Ready" : "Error"));
          if (!ok && msg) {
            console.error("[scheme_3d]", msg);
          }
        };
      },
      on_init: function () {
        wireTextBarDomOnce();
        // Kick off manifest sync & WebSocket after wasm_exports + wasm_memory are bound.
        setTimeout(startBridge, 0);
      },
    });
  }
})();
