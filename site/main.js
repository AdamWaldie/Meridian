// The hero's download button offers the visitor's own platform; without a match it leads to the list.
const hero = document.getElementById("hero-download");
const ua = navigator.userAgent;
const own = /Windows/.test(ua) ? ["windows", "Windows"]
  : /Linux/.test(ua) && !/Android/.test(ua) ? ["linux", "Linux"]
  : /Macintosh/.test(ua) ? ["dmg", "macOS"] : null;
if (hero && own) {
  hero.href = window.FACTS[own[0]];
  hero.textContent = `Download for ${own[1]}`;
}

// The header's star count, from GitHub's public API, kept for an hour so a visit makes at most one call.
(async () => {
  const out = document.getElementById("star-count");
  if (!out) return;
  const key = "meridian-stars";
  let stars;
  try {
    const saved = JSON.parse(localStorage.getItem(key) || "null");
    if (saved && Date.now() - saved.at < 3600e3) stars = saved.stars;
  } catch {}
  if (stars === undefined) {
    try {
      const res = await fetch("https://api.github.com/repos/AdamWaldie/meridian", { headers: { Accept: "application/vnd.github+json" } });
      if (!res.ok) return;
      stars = (await res.json()).stargazers_count;
      localStorage.setItem(key, JSON.stringify({ stars, at: Date.now() }));
    } catch { return; }
  }
  if (typeof stars !== "number" || !stars) return;
  out.textContent = stars >= 1000 ? `${(stars / 1000).toFixed(stars >= 10000 ? 0 : 1).replace(/\.0$/, "")}k` : String(stars);
  out.closest(".stars").hidden = false;
})();
