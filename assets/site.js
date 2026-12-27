const d = document.body.dataset;
for (const pre of document.querySelectorAll("pre")) {
  const box = document.createElement("div");
  box.className = "codebox";
  (pre.closest(".highlighter-rouge") || pre).before(box);
  box.append(pre);
  if (!navigator.clipboard) continue;
  const b = document.createElement("button");
  b.className = "copy";
  b.textContent = d.copy;
  b.onclick = async () => {
    await navigator.clipboard.writeText(pre.innerText);
    b.textContent = d.copied;
    setTimeout(() => (b.textContent = d.copy), 1600);
  };
  box.append(b);
}
for (const table of document.querySelectorAll("table")) {
  const box = document.createElement("div");
  box.className = "scroll";
  table.before(box);
  box.append(table);
}
// A picture first, to save data. The real app loads when asked.
for (const demo of document.querySelectorAll(".demo[data-app]")) {
  const img = demo.querySelector("img");
  const b = document.createElement("button");
  b.textContent = d.try;
  b.onclick = () => {
    const app = document.createElement("iframe");
    app.src = d.demo + demo.dataset.app + ".html";
    app.title = img.alt;
    if (demo.dataset.page) {
      // The component gallery opens on the page it finds here.
      try { localStorage.setItem("p-rust:docs.prust.components", demo.dataset.page); } catch {}
      app.style.height = Math.max(img.clientHeight, 340) + "px";
    }
    img.replaceWith(app);
    b.remove();
    app.focus();
  };
  img.after(b);
}
