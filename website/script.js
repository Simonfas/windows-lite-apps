(function () {
  const root = document.documentElement;
  const themeButtons = document.querySelectorAll("[data-theme-toggle]");
  const labels = root.lang === "da"
    ? { dark: "Mørk tilstand", light: "Lys tilstand" }
    : { dark: "Dark mode", light: "Light mode" };

  let theme = localStorage.getItem("wla-theme") ||
    (window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light");

  function applyTheme() {
    root.dataset.theme = theme;
    themeButtons.forEach(function (button) {
      button.textContent = theme === "dark" ? labels.light : labels.dark;
    });
    localStorage.setItem("wla-theme", theme);
  }

  themeButtons.forEach(function (button) {
    button.addEventListener("click", function () {
      theme = theme === "dark" ? "light" : "dark";
      applyTheme();
    });
  });

  applyTheme();
})();
