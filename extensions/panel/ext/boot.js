import init from "./pkg/karakulak_panel.js";

// The look chosen in Settings, before the page first draws (see theme.css).
for (const key of ["theme", "accent", "text", "motion"]) {
  const value = localStorage.getItem("karakulak-" + key);
  if (value) document.documentElement.dataset[key] = value;
}
init();
