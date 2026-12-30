// Runs first in the app's page (login.rs): the pass that shows this browser is yours goes with every request. It's kept in
// the page's own storage, which no other address or port can read. Without one, on to the sign-in screen.
"use strict";
(() => {
  let pass = null; try { pass = localStorage.getItem("deskbudaiPass"); } catch (e) {}
  let going = false;
  window.signInAgain = () => { if (going) return; going = true; location.replace("/sign-in"); };
  // (as is, for the few things that can't send a header: events and sounds)
  window.passed = (u) => u + (u.includes("?") ? "&" : "?") + "pass=" + pass;
  if (!pass || location.search.includes("in=")) { going = true; window.stop(); location.replace("/sign-in" + location.search); return; }
  const plain = window.fetch.bind(window);
  window.fetch = async (path, o = {}) => {
    if (typeof path !== "string" || !path.startsWith("/api/")) return plain(path, o);
    const r = await plain(path, {...o, headers: {...(o.headers || {}), "X-Deskbot-Pass": pass}});
    if (r.status === 401 && path !== "/api/login/as") signInAgain();
    return r;
  };
})();
