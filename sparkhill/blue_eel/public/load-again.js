// Loads a part of the app again when it doesn't come (deploy decision 0005,
// items 1 and 2). For a minute or two around a deploy, some of the servers
// have the new version and some the old, and a page can ask one for a file
// only the other has. It runs before the app, as a file of the site's own so
// the Content Security Policy needs no inline script.
//
// A part that fails is asked for four more times over 15 seconds. After two
// of those it asks /build-files.txt (`chores carry-files`), which lists the
// files of the live version and of the one before it. A part that isn't
// there belongs to an older page, so the page reloads, once for each part.
// Nothing is asked when nothing fails.
(function () {
  var PART = /^\/assets\/[\w.-]+-dxh[0-9a-f]+\.(js|wasm)$/;
  var WAITS = [1000, 2000, 4000, 8000];
  var LIST = "/build-files.txt";
  var FIRST_LINE = "# Files named by their contents";
  // This tab's storage: the part it last reloaded for, so it can't loop.
  var KEY = "blueeel.reloaded_for";
  var ask = window.fetch.bind(window);

  // The address of a part of the app, or null for anything else.
  function part(address) {
    try {
      var url = new URL(address, location.href);
      return url.origin === location.origin && PART.test(url.pathname) ? url.pathname : null;
    } catch (e) {
      return null;
    }
  }

  // Whether the live site says it has no such part. Offline, or with no list
  // to read, nobody knows, so no.
  async function gone(path) {
    try {
      var response = await ask(LIST, { cache: "no-store" });
      var text = response.ok ? await response.text() : "";
      return text.startsWith(FIRST_LINE) && !text.includes(" " + path.slice(1) + "\n");
    } catch (e) {
      return false;
    }
  }

  function reloadOnce(path) {
    try {
      if (sessionStorage.getItem(KEY) === path) return false;
      sessionStorage.setItem(KEY, path);
    } catch (e) {
      return false;
    }
    location.reload();
    return true;
  }

  // Waits before try number `tries` at `path`. False when there are no more.
  async function wait(path, tries) {
    if (tries > WAITS.length) return false;
    // The page is on its way out, so the part never comes.
    if (tries === 3 && (await gone(path)) && reloadOnce(path)) await new Promise(function () {});
    await new Promise(function (done) { setTimeout(done, WAITS[tries - 1]); });
    return true;
  }

  // The app's wasm and its late parts come through fetch. A site can answer
  // a missing file with a page, so a page is no part.
  window.fetch = async function (input, init) {
    var path = part(input instanceof Request ? input.url : input);
    if (!path) return ask(input, init);
    for (var tries = 1; ; tries++) {
      var response = null, failure = null;
      try {
        response = await ask(path, tries > 1 ? { cache: "reload" } : undefined);
        if (response.ok && !(response.headers.get("content-type") || "").startsWith("text/html")) return response;
      } catch (e) {
        failure = e;
      }
      if (!(await wait(path, tries))) {
        if (failure) throw failure;
        return response;
      }
    }
  };

  // The app's own script comes through its tag in the page. A browser may
  // remember that an address failed, so each new tag asks for a new one.
  var scripts = {};
  window.addEventListener("error", async function (event) {
    var failed = event.target;
    var path = failed instanceof HTMLScriptElement && part(failed.src);
    if (!path) return;
    var tries = (scripts[path] = (scripts[path] || 0) + 1);
    if (!(await wait(path, tries))) return;
    var script = document.createElement("script");
    script.type = failed.type;
    script.src = path + "?again=" + tries;
    document.head.append(script);
  }, true);
})();
