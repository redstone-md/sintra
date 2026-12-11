// Reads the page for the model: visible text in reading order, with each
// interactive element numbered as [n]. Runs in an isolated world, so the
// page's own scripts neither see the refs nor change what this reads. The
// refs are kept for locate.js until the next snapshot.
(() => {
  const MAX_NAME = 80;
  const MAX_PARTS = 4000;
  const SKIP = new Set(["SCRIPT", "STYLE", "NOSCRIPT", "TEMPLATE", "HEAD", "META", "LINK", "SVG"]);
  const ROLES = /^(button|link|checkbox|radio|tab|menuitem|menuitemcheckbox|option|switch|textbox|searchbox|combobox|slider|spinbutton|gridcell|treeitem)$/;
  const refs = [];
  const parts = [];
  const frames = [];
  const clean = (text) => (text || "").replace(/\s+/g, " ").trim();
  const short = (text) => {
    const t = clean(text);
    return t.length > MAX_NAME ? t.slice(0, MAX_NAME) + "…" : t;
  };
  const pointer = (el) => {
    if (getComputedStyle(el).cursor !== "pointer") return false;
    const parent = el.parentElement;
    return !parent || getComputedStyle(parent).cursor !== "pointer";
  };
  const interactive = (el) => {
    if (el === document.body || el === document.documentElement) return false;
    const tag = el.tagName;
    if (tag === "A") return el.hasAttribute("href");
    if (["BUTTON", "INPUT", "SELECT", "TEXTAREA", "SUMMARY", "CANVAS"].includes(tag)) return true;
    if (ROLES.test(el.getAttribute("role") || "")) return true;
    if (el.isContentEditable && !(el.parentElement && el.parentElement.isContentEditable)) return true;
    return el.hasAttribute("onclick") || pointer(el);
  };
  const kind = (el) => {
    const role = el.getAttribute("role");
    if (role) return role;
    switch (el.tagName) {
      case "A": return "link";
      case "BUTTON": case "SUMMARY": return "button";
      case "SELECT": return "select";
      case "TEXTAREA": return "textbox";
      case "CANVAS": return `canvas ${el.width}x${el.height}`;
      case "INPUT": {
        const type = (el.type || "text").toLowerCase();
        if (["button", "submit", "reset", "image"].includes(type)) return "button";
        if (["checkbox", "radio", "range", "file", "color", "date"].includes(type)) return type;
        return "textbox";
      }
      default: return el.isContentEditable ? "textbox" : "clickable";
    }
  };
  const describe = (el) => {
    const name = short(
      el.getAttribute("aria-label") || el.getAttribute("alt") || el.getAttribute("title") ||
      el.getAttribute("placeholder") || el.innerText || el.value || el.getAttribute("name") || "",
    );
    let line = kind(el) + (name ? ` "${name}"` : "");
    if (el.tagName === "INPUT" || el.tagName === "TEXTAREA") {
      const type = (el.type || "").toLowerCase();
      if (type === "checkbox" || type === "radio") line += el.checked ? " checked" : "";
      else if (type === "password") line += el.value ? " value=(hidden)" : "";
      else if (el.value && el.value !== name) line += ` value="${short(el.value)}"`;
    }
    if (el.tagName === "SELECT") {
      const chosen = el.selectedOptions[0];
      line += ` value="${short(chosen ? chosen.text : "")}" options: ${[...el.options].slice(0, 20).map((o) => short(o.text)).join(" | ")}`;
    }
    if (el.tagName === "A") {
      const href = el.getAttribute("href") || "";
      if (!href.startsWith("javascript:")) line += ` -> ${href.slice(0, 120)}`;
    }
    if (el.disabled || el.getAttribute("aria-disabled") === "true") line += " disabled";
    if (el.getAttribute("aria-pressed") === "true" || el.getAttribute("aria-selected") === "true") line += " selected";
    return line;
  };
  // A layer of absolutely positioned children, such as a chessground board
  // of <piece> nodes, has no text or controls to list; the model reads it
  // with browser.inspect.
  const MIN_LAYER = 120;
  const MIN_ITEMS = 8;
  const layer = (el, rect) => {
    if (rect.width < MIN_LAYER || rect.height < MIN_LAYER || el.children.length < MIN_ITEMS) return null;
    let placed = 0;
    for (const child of el.children) {
      const position = getComputedStyle(child).position;
      if (position === "absolute" || position === "fixed") placed += 1;
    }
    if (placed < MIN_ITEMS) return null;
    const tag = el.tagName.toLowerCase();
    const cls = typeof el.className === "string" ? el.className.split(/\s+/).filter(Boolean)[0] : "";
    const selector = el.id ? `#${el.id}` : cls ? `${tag}.${cls}` : tag;
    return `{layer ${selector} at ${Math.round(rect.left)},${Math.round(rect.top)} ${Math.round(rect.width)}x${Math.round(rect.height)}, ${placed} positioned items: read with browser.inspect}`;
  };
  const block = (style) => !style.display.startsWith("inline") && style.display !== "contents";
  const walk = (node) => {
    if (parts.length > MAX_PARTS) return;
    if (node.nodeType === Node.TEXT_NODE) {
      const text = clean(node.textContent);
      if (text) parts.push(text);
      return;
    }
    if (node.nodeType !== Node.ELEMENT_NODE || SKIP.has(node.tagName.toUpperCase())) return;
    const el = node;
    const style = getComputedStyle(el);
    if (style.display === "none" || style.visibility === "hidden") return;
    if (el.tagName === "IFRAME" || el.tagName === "FRAME") {
      if (el.src) frames.push(el.src.slice(0, 200));
      return;
    }
    const rect = el.getBoundingClientRect();
    const sized = rect.width > 0 && rect.height > 0;
    const positioned = sized && layer(el, rect);
    if (sized && interactive(el)) {
      refs.push(el);
      parts.push(`[${refs.length}] ${describe(el)}` + (positioned ? ` ${positioned}` : ""));
      if (block(style)) parts.push("\n");
      return;
    }
    const heading = /^H[1-6]$/.test(el.tagName);
    if (block(style)) parts.push("\n");
    if (positioned) parts.push(positioned, "\n");
    if (heading) parts.push("#");
    for (const child of el.childNodes) walk(child);
    if (el.shadowRoot) for (const child of el.shadowRoot.childNodes) walk(child);
    if (block(style)) parts.push("\n");
  };
  if (document.body) walk(document.body);
  globalThis.__sintraRefs = refs;
  const text = parts
    .join(" ")
    .split("\n")
    .map(clean)
    .filter((line) => line && line !== "#")
    .join("\n");
  const root = document.scrollingElement || document.documentElement;
  return JSON.stringify({
    title: document.title || "",
    url: location.href,
    text,
    frames,
    scroll_y: window.scrollY,
    scroll_height: root ? root.scrollHeight : 0,
    viewport_height: window.innerHeight,
  });
})()
