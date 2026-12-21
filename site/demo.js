// Only the synthetic orders bundled with this page are used in the demo.
const keys = [...document.querySelectorAll("input")];
const download = document.querySelector("#result");
function render() {
  const selected = keys.filter(k => k.checked).map(k => k.value);
  const data = samples[selected.join(",")];
  const rows = data.trimEnd().split("\n");
  const body = document.querySelector("tbody");
  body.replaceChildren();
  const header = document.querySelector("thead");
  header.replaceChildren();
  rows.forEach((row, index) => {
    const tr = (index ? body : header).insertRow();
    row.split(",").forEach(field => {
      const cell = document.createElement(index ? "td" : "th");
      cell.textContent = field;
      tr.append(cell);
    });
  });
  const file = new Blob([data], { type: "text/csv;charset=utf-8" });
  document.querySelector("#rows").textContent = (rows.length - 1).toLocaleString("en-US");
  document.querySelector("#bytes").textContent = file.size.toLocaleString("en-US");
  document.querySelector("#percent").textContent = ((file.size / inputSize - 1) * 100).toFixed(1) + "%";
  if (download.href) URL.revokeObjectURL(download.href);
  download.href = URL.createObjectURL(file);
  document.querySelector(".scroll").scrollTop = 0;
}
keys.forEach(key => key.addEventListener("change", render));
render();
