// Reports the boxes of the elements a selector matches and of their visible
// descendants, in viewport pixels, with tag, id, classes, label and own text.
// Squares of boards such as chessground are not elements and pieces sit
// there by CSS transforms, so boxes are the only way to find them. The first
// match scrolls into view when it is not fully visible. Placeholders are
// filled with JSON values by the driver.
((selector, maxMatches, maxNodes) => {
  const MAX_TEXT = 60;
  const clean = (text) => (text || "").replace(/\s+/g, " ").trim();
  const short = (text) => {
    const t = clean(text);
    return t.length > MAX_TEXT ? t.slice(0, MAX_TEXT) + "…" : t;
  };
  const all = [...document.querySelectorAll(selector)];
  const first = all[0];
  if (first) {
    const r = first.getBoundingClientRect();
    if (r.top < 0 || r.left < 0 || r.bottom > innerHeight || r.right > innerWidth) {
      first.scrollIntoView({ block: "center", inline: "center" });
    }
  }
  const nodes = [];
  let omitted = 0;
  const visible = (el) => {
    const style = getComputedStyle(el);
    if (style.display === "none" || style.visibility === "hidden" || style.opacity === "0") return null;
    const r = el.getBoundingClientRect();
    return r.width > 0 && r.height > 0 ? r : null;
  };
  const own = (el) =>
    short([...el.childNodes].filter((n) => n.nodeType === Node.TEXT_NODE).map((n) => n.textContent).join(" "));
  const visit = (el, depth) => {
    const r = visible(el);
    if (!r) return;
    if (nodes.length >= maxNodes) {
      omitted += 1;
      return;
    }
    nodes.push({
      depth,
      tag: el.tagName.toLowerCase(),
      id: el.id || "",
      classes: typeof el.className === "string" ? el.className.split(/\s+/).filter(Boolean).slice(0, 6) : [],
      label: short(el.getAttribute("aria-label") || el.getAttribute("title") || el.getAttribute("alt") || ""),
      text: own(el),
      x: r.left,
      y: r.top,
      width: r.width,
      height: r.height,
    });
    for (const child of el.children) visit(child, depth + 1);
  };
  for (const el of all.slice(0, maxMatches)) visit(el, 0);
  return JSON.stringify({
    selector,
    matched: all.length,
    nodes,
    omitted,
    viewport_width: document.documentElement.clientWidth || innerWidth,
    viewport_height: document.documentElement.clientHeight || innerHeight,
  });
})(__SELECTOR__, __MAX_MATCHES__, __MAX_NODES__)
