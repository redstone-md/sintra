// Finds an element by snapshot ref or CSS selector, scrolls it into view
// and returns its box in viewport pixels, or null. Placeholders are filled
// with JSON values by the driver.
((ref, selector) => {
  let el = null;
  if (ref !== null) el = (globalThis.__sintraRefs || [])[ref - 1] || null;
  else el = document.querySelector(selector);
  if (!el || !el.isConnected) return null;
  el.scrollIntoView({ block: "center", inline: "center" });
  const r = el.getBoundingClientRect();
  return JSON.stringify({ x: r.left, y: r.top, width: r.width, height: r.height });
})(__REF__, __SELECTOR__)
