/**
 * New tab → T-0. Lives in its own file because extension pages block inline scripts.
 */

const TERMINAL_URL = "http://127.0.0.1:4321/";
const RETRY_MS = 2000;

const down = document.getElementById("down");
const retry = document.getElementById("retry");
let timer;

async function openTerminal() {
  clearTimeout(timer);
  try {
    // Probe first: redirecting to a dead port leaves the browser's error page.
    const response = await fetch(TERMINAL_URL, {
      cache: "no-store",
      signal: AbortSignal.timeout(RETRY_MS),
    });
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    location.replace(TERMINAL_URL);
  } catch {
    down.hidden = false;
    timer = setTimeout(openTerminal, RETRY_MS);
  }
}

retry.addEventListener("click", openTerminal);
openTerminal();
