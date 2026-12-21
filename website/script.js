(function () {
  const root = document.documentElement;
  const themeButton = document.getElementById("theme-toggle");
  const labels = root.lang === "da"
    ? { dark: "Mørk tilstand", light: "Lys tilstand" }
    : { dark: "Dark mode", light: "Light mode" };

  let theme = localStorage.getItem("wla-theme") ||
    (window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light");

  function applyTheme() {
    root.dataset.theme = theme;
    themeButton.textContent = theme === "dark" ? labels.light : labels.dark;
    localStorage.setItem("wla-theme", theme);
  }

  themeButton.addEventListener("click", function () {
    theme = theme === "dark" ? "light" : "dark";
    applyTheme();
  });

  applyTheme();
})();
