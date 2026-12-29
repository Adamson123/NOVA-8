(function () {
  "use strict";

  const STORAGE_KEY = "nova8-number-lab-v1";
  const ACCENTS = ["amber", "blue", "teal", "violet"];
  const SOURCES = [
    { value: "auto", label: "Auto" },
    { value: "10", label: "Decimal" },
    { value: "16", label: "Hex" },
    { value: "2", label: "Binary" },
    { value: "8", label: "Octal" },
    { value: "36", label: "Base 36" },
  ];
  const TARGETS = [
    { key: "dec", label: "Decimal" },
    { key: "hex", label: "Hex" },
    { key: "bin", label: "Binary" },
    { key: "oct", label: "Octal" },
    { key: "b36", label: "Base 36" },
    { key: "signed", label: "Signed" },
    { key: "char", label: "Char" },
    { key: "all", label: "All" },
  ];

  const grid = document.getElementById("boxes");
  const addButton = document.getElementById("add-box");
  const resetButton = document.getElementById("reset");
  const layoutButtons = Array.from(document.querySelectorAll("[data-layout]"));

  function makeId() {
    if (globalThis.crypto && typeof globalThis.crypto.randomUUID === "function") {
      return "box-" + globalThis.crypto.randomUUID();
    }
    return "box-" + Math.random().toString(36).slice(2, 10);
  }

  function makeBox() {
    return { id: makeId(), value: "", source: "auto", target: "all" };
  }

  function defaultState() {
    return { layout: "side", boxes: [makeBox(), makeBox()] };
  }

  function loadState() {
    try {
      const saved = JSON.parse(localStorage.getItem(STORAGE_KEY));
      if (saved && Array.isArray(saved.boxes) && saved.boxes.length > 0) {
        const boxes = saved.boxes.map((box) => ({
          id: typeof box.id === "string" && box.id ? box.id : makeId(),
          value: typeof box.value === "string" ? box.value : "",
          source: SOURCES.some((s) => s.value === box.source) ? box.source : "auto",
          target: TARGETS.some((t) => t.key === box.target) ? box.target : "all",
        }));
        return { layout: saved.layout === "vertical" ? "vertical" : "side", boxes };
      }
    } catch (_) {
      // localStorage can be unavailable or contain older data.
    }
    return defaultState();
  }

  function saveState() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(state));
    } catch (_) {
      // The converter still works without persistence.
    }
  }

  let state = loadState();

  function escapeHTML(value) {
    return String(value).replace(/[&<>"']/g, (char) => ({
      "&": "&amp;",
      "<": "&lt;",
      ">": "&gt;",
      '"': "&quot;",
      "'": "&#39;",
    }[char]));
  }

  function applyLayout() {
    grid.className = "grid " + state.layout;
    for (const button of layoutButtons) {
      const active = button.dataset.layout === state.layout;
      button.classList.toggle("active", active);
      button.setAttribute("aria-pressed", String(active));
    }
  }

  function cardHTML(box, index) {
    const accent = ACCENTS[index % ACCENTS.length];
    const sourceOptions = SOURCES.map((source) =>
      `<option value="${source.value}"${box.source === source.value ? " selected" : ""}>${source.label}</option>`
    ).join("");
    const targetButtons = TARGETS.map((target) =>
      `<button type="button" class="target${box.target === target.key ? " active" : ""}" data-target="${target.key}" aria-pressed="${box.target === target.key}">${target.label}</button>`
    ).join("");
    const removeDisabled = state.boxes.length <= 1 ? " disabled" : "";

    return `<article class="card" data-id="${escapeHTML(box.id)}" style="--accent: var(--${accent})">
      <div class="box-head">
        <div class="box-title"><span class="box-dot"></span><span>Box ${index + 1}</span></div>
        <button type="button" class="icon-button" data-action="remove" aria-label="Remove box ${index + 1}" title="Remove box"${removeDisabled}>×</button>
      </div>
      <div class="input-row">
        <label class="source-field">
          <span>Read as</span>
          <select data-role="source" aria-label="Read the number as">${sourceOptions}</select>
        </label>
        <input class="number-input" data-role="input" value="${escapeHTML(box.value)}" placeholder="Paste a number…" spellcheck="false" autocomplete="off" autocapitalize="off" aria-label="Number in box ${index + 1}" />
      </div>
      <div class="targets" role="group" aria-label="Convert to">${targetButtons}</div>
      <div class="result-slot" data-role="result"></div>
    </article>`;
  }

  function render() {
    applyLayout();
    grid.innerHTML = state.boxes.map(cardHTML).join("");
    for (const box of state.boxes) updateBox(box.id);
  }

  function formatRow(format) {
    const meta = format.meta ? `<span class="unit">${escapeHTML(format.meta)}</span>` : "";
    const copy = format.copy ? ` data-copy="${escapeHTML(format.copy)}"` : " disabled";
    return `<div class="result-row">
      <div class="result-label">${format.label}</div>
      <div class="result-value ${format.key}">${escapeHTML(format.value)}${meta}</div>
      <button type="button" class="copy-button"${copy}>Copy</button>
    </div>`;
  }

  function updateBox(id) {
    const box = state.boxes.find((item) => item.id === id);
    const card = grid.querySelector(`[data-id="${CSS.escape(id)}"]`);
    if (!box || !card) return;
    const slot = card.querySelector('[data-role="result"]');

    if (!box.value.trim()) {
      slot.innerHTML = `<div class="empty-state"><strong>Ready when you are.</strong><span>Paste a number to see its conversions.</span></div>`;
      return;
    }

    let parsed;
    try {
      parsed = NumberLab.parseNumber(box.value, box.source);
    } catch (error) {
      slot.innerHTML = `<div class="error-state"><strong>Could not read that.</strong><span>${escapeHTML(error.message)}</span></div>`;
      return;
    }

    const formats = NumberLab.formatAll(parsed.value);
    const info = NumberLab.bitInfo(parsed.value);
    const auto = box.source === "auto" ? " (auto)" : "";
    const meta = `Read as base ${parsed.base}${auto} · ${info.bits} bit${info.bits === 1 ? "" : "s"} · ${info.bytes} byte${info.bytes === 1 ? "" : "s"}`;

    if (box.target === "all") {
      slot.innerHTML = `<div class="result-list">${formats.map(formatRow).join("")}</div><div class="result-meta">${escapeHTML(meta)}</div>`;
      return;
    }

    if (box.target === "signed") {
      const rows = NumberLab.signedTable(parsed.value).map((row) => {
        const copy = ` data-copy="${escapeHTML(row.signed)}"`;
        return `<tr>
          <td>${row.width}-bit</td>
          <td>${row.unsigned}</td>
          <td>${row.signed}</td>
          <td><button type="button" class="copy-button"${copy}>Copy</button></td>
        </tr>`;
      }).join("");
      slot.innerHTML = `<table class="signed-table">
        <thead><tr><th>Width</th><th>Unsigned</th><th>Signed</th><th></th></tr></thead>
        <tbody>${rows}</tbody>
      </table>
      <div class="result-meta">Two’s complement of the low bits. ${escapeHTML(meta)}</div>`;
      return;
    }

    const format = formats.find((item) => item.key === box.target);
    if (!format) return;
    const formatMeta = format.meta ? ` · ${format.meta}` : "";
    const copy = format.copy ? ` data-copy="${escapeHTML(format.copy)}"` : " disabled";
    slot.innerHTML = `<div class="single-result">
      <div class="result-label">${format.label}</div>
      <div class="big-value ${format.key}">${escapeHTML(format.value)}</div>
      <div class="result-meta">${escapeHTML(meta + formatMeta)}</div>
      <button type="button" class="copy-main"${copy}>Copy ${format.label.toLowerCase()}</button>
    </div>`;
  }

  function focusBox(id) {
    requestAnimationFrame(() => {
      const card = grid.querySelector(`[data-id="${CSS.escape(id)}"]`);
      const input = card && card.querySelector('[data-role="input"]');
      if (input) input.focus();
    });
  }

  async function copyText(text) {
    if (!text) return false;
    try {
      if (navigator.clipboard && window.isSecureContext) {
        await navigator.clipboard.writeText(text);
        return true;
      }
    } catch (_) {
      // Fall through to the older copy path.
    }
    try {
      const helper = document.createElement("textarea");
      helper.value = text;
      helper.setAttribute("readonly", "");
      helper.style.position = "fixed";
      helper.style.left = "-9999px";
      document.body.appendChild(helper);
      helper.select();
      const copied = document.execCommand("copy");
      helper.remove();
      return copied;
    } catch (_) {
      return false;
    }
  }

  async function copyFromButton(button) {
    const text = button.getAttribute("data-copy") || "";
    if (!text) return;
    const copied = await copyText(text);
    const original = button.textContent;
    button.textContent = copied ? "Copied" : "Copy failed";
    button.classList.toggle("copied", copied);
    window.setTimeout(() => {
      button.textContent = original;
      button.classList.remove("copied");
    }, 1200);
  }

  grid.addEventListener("input", (event) => {
    const input = event.target.closest('[data-role="input"]');
    if (!input) return;
    const card = input.closest(".card");
    const box = state.boxes.find((item) => item.id === card.dataset.id);
    if (!box) return;
    box.value = input.value;
    saveState();
    updateBox(box.id);
  });

  grid.addEventListener("change", (event) => {
    const select = event.target.closest('[data-role="source"]');
    if (!select) return;
    const card = select.closest(".card");
    const box = state.boxes.find((item) => item.id === card.dataset.id);
    if (!box) return;
    box.source = select.value;
    saveState();
    render();
  });

  grid.addEventListener("click", (event) => {
    const copyButton = event.target.closest("[data-copy]");
    if (copyButton) {
      copyFromButton(copyButton);
      return;
    }

    const targetButton = event.target.closest("[data-target]");
    if (targetButton) {
      const card = targetButton.closest(".card");
      const box = state.boxes.find((item) => item.id === card.dataset.id);
      if (!box) return;
      box.target = targetButton.dataset.target;
      saveState();
      render();
      return;
    }

    const removeButton = event.target.closest('[data-action="remove"]');
    if (removeButton) {
      if (state.boxes.length <= 1) return;
      const card = removeButton.closest(".card");
      state.boxes = state.boxes.filter((item) => item.id !== card.dataset.id);
      saveState();
      render();
    }
  });

  addButton.addEventListener("click", () => {
    const box = makeBox();
    state.boxes.push(box);
    saveState();
    render();
    focusBox(box.id);
  });

  resetButton.addEventListener("click", () => {
    state = defaultState();
    saveState();
    render();
  });

  for (const button of layoutButtons) {
    button.addEventListener("click", () => {
      state.layout = button.dataset.layout;
      saveState();
      applyLayout();
    });
  }

  render();
})();
