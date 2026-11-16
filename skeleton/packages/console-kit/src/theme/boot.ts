export const THEME_KEY = "kyrbeis-theme";

/** Runs before first paint. Apps render it in `<head>`; the Kit never injects raw HTML. */
export const themeBootScript = `(function(){var t="system";try{var v=localStorage.getItem("${THEME_KEY}");if(v==="light"||v==="dark"||v==="system"){t=v}}catch(e){}document.documentElement.dataset.theme=t})();`;
