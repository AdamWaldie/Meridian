// Facts every site version shows. Change them here, not in the pages: each page
// has the same text written in, and this script fills [data-fact] and
// [data-fact-href] elements from it. The Pages workflow sets `version` from
// the latest release on every deploy, so a release needs no edit here.
window.FACTS = {
  name: "Meridian",
  version: "0.2.0",
  macos: "macOS 15 or later",
  windowsMin: "Windows 10 (2004) or later",
  linuxMin: "Ubuntu 24.04 or later",
  // Measured on a MacBook Air (M1, 16 GB): the installed app, the agent command inside it included.
  appSize: "8.0 MB",
  // Idle, a minute after launch with sample data: CPU from process time, memory from `footprint`.
  idleCpu: "0.07%",
  idleRam: "52 MB",
  accounts: "0",
  repo: "https://github.com/YOUR-OWNER/meridian",
  // The release workflow attaches copies without the version to every release, so these never change.
  dmg: "https://github.com/YOUR-OWNER/meridian/releases/latest/download/Meridian.dmg",
  windows: "https://github.com/YOUR-OWNER/meridian/releases/latest/download/Meridian-windows-x64.zip",
  windowsArm: "https://github.com/YOUR-OWNER/meridian/releases/latest/download/Meridian-windows-arm64.zip",
  linux: "https://github.com/YOUR-OWNER/meridian/releases/latest/download/Meridian-linux-x86_64.tar.gz",
  releases: "https://github.com/YOUR-OWNER/meridian/releases",
  donate: "https://ko-fi.com/igorrivera",
  build: "https://github.com/YOUR-OWNER/meridian#build-from-source",
  license: "https://github.com/YOUR-OWNER/meridian/blob/main/LICENSE",
};

(() => {
  const facts = window.FACTS;
  const fill = () => {
    for (const el of document.querySelectorAll("[data-fact]")) {
      const value = facts[el.dataset.fact];
      if (value !== undefined) el.textContent = value;
    }
    for (const el of document.querySelectorAll("[data-fact-href]")) {
      const value = facts[el.dataset.factHref];
      if (value !== undefined) el.setAttribute("href", value);
    }
  };
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", fill);
  else fill();
})();
