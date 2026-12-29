// Only read rendered Music metadata. No forms, cookies or internal page state.
(() => {
  const local = ["tauri.localhost","localhost"].includes(location.hostname);
  if (fixture ? !local : location.origin !== "https://music.youtube.com") return null;
  const lists = expected === "lists", home = expected === "@home", history = expected === "@history";
  const path = location.pathname.replace(/\/$/, "");
  const listIds = new URL(location.href).searchParams.getAll("list");
  if (!fixture && (lists ? path !== "/library/playlists" : home ? location.pathname !== "/" :
      history ? path !== "/history" : path !== "/playlist" ||
      listIds.length !== 1 || listIds[0] !== expected)) return null;
  if (!fixture && (lists || home || history) && listIds.length) return null;

  const label = el => (el?.innerText || "").trim().replace(/\s+/g," ").slice(0,170);
  const visible = el => el && !el.closest("[hidden]") &&
    el.getClientRects().length > 0 && getComputedStyle(el).visibility !== "hidden";
  const first = (root,selector) => Array.from(root.querySelectorAll(selector)).find(visible);
  function picture(el) {
    try {
      const u = new URL(el?.currentSrc || el?.src);
      return u.protocol === "https:" && !u.username && !u.password && !u.port &&
        /^(?:yt3\.(?:googleusercontent\.com|ggpht\.com)|lh3\.googleusercontent\.com|i\.ytimg\.com)$/.test(u.hostname)
        && u.href.length <= 1024 ? u.href : "";
    } catch { return ""; }
  }
  const face = first(document,"ytmusic-nav-bar ytmusic-settings-button-renderer img, ytmusic-nav-bar #avatar-btn img, ytmusic-nav-bar button[aria-haspopup] img, ytmusic-nav-bar yt-img-shadow#avatar img, ytmusic-nav-bar #avatar img, ytmusic-nav-bar #settings-button img, ytmusic-nav-bar img[src*='yt3.']");
  const avatar = picture(face);
  const root = first(document,"ytmusic-browse-response") || first(document,"ytmusic-browse, main");
  if (!root) return null;
  // A playlist can also render a shelf of unrelated recommendations below it.
  const scope = !lists && !home && !history
    ? first(root,"ytmusic-playlist-shelf-renderer") || root : root;
  const links = [], seen = new Set();
  const selector = lists ? 'a[href*="list="], a[href*="/browse/VL"]' : 'a[href*="watch?"]';
  let last, fragment = false;
  // Some Music layouts expose the user's pinned playlists in the guide
  // before the library grid has finished. Only consider visible playlist
  // entries on the library route, after rows from the main grid.
  const candidates = Array.from(scope.querySelectorAll(selector));
  if (lists && avatar) {
    candidates.push(...document.querySelectorAll(
      'ytmusic-guide-entry-renderer a[href*="list="], ytmusic-guide-entry-renderer a[href*="/browse/VL"]'));
  }
  for (const el of candidates) {
    if (links.length === 300) break;
    if (!visible(el)) continue;
    const guide = el.closest("ytmusic-guide-entry-renderer");
    const box = guide || el.closest("ytmusic-responsive-list-item-renderer, ytmusic-two-row-item-renderer, ytmusic-playlist-card-renderer, ytmusic-grid-item-renderer, article, [role=listitem]") || el;
    let link;
    try { link=new URL(el.getAttribute("href"),"https://music.youtube.com"); } catch {continue;}
    if (link.origin !== "https://music.youtube.com" || link.username || link.password) continue;
    const route = link.pathname.replace(/\/$/, "");
    const browse = lists && route.match(/^\/browse\/VL([A-Za-z0-9_-]+)$/);
    if (!browse && route !== (lists ? "/playlist" : "/watch")) continue;
    const ids = link.searchParams.getAll(lists ? "list" : "v");
    const id = browse ? browse[1] : ids.length === 1 && ids[0];
    if (guide && (!lists || !avatar || !id || !id.startsWith("PL"))) continue;
    const title = (guide && label(guide.querySelector(".title, #title"))) || label(el) || label(box.querySelector(".title, #title")) ||
      (el.getAttribute("title") || "").trim().slice(0,170);
    if (!id || !title || !(lists ? /^(?:[A-Za-z0-9_-]{6,128}|LM|LL)$/ : /^[A-Za-z0-9_-]{11}$/).test(id) || seen.has(id)) continue;
    const by=label(box.querySelector('a[href*="/channel/"], a[href*="/browse/UC"]'));
    const art=picture(box.querySelector("ytmusic-thumbnail-renderer img, img#img, img"));
    links.push([id,title,by,art]);
    seen.add(id);
    if (guide) fragment=true;
    else last=el;
  }
  const more = first(scope,"ytmusic-continuation-item-renderer, ytmusic-continuation-renderer, #continuations [role=progressbar]");
  let pending = false;
  if (!fixture && links.length && links.length < 300 && !home) {
    const edge = more || last;
    const before = edge?.getBoundingClientRect().bottom;
    if (edge && (more || before > innerHeight - 12)) {
      edge.scrollIntoView({block:"center",behavior:"instant"});
      pending = !!more || Math.abs(before - edge.getBoundingClientRect().bottom) > 1;
    }
  }
  // Only an explicit empty-state renderer counts. An absent grid or loading
  // placeholder with a valid avatar must not erase a previously loaded page.
  const empty = !links.length && !more && !!first(scope,
    "ytmusic-library-empty-state-renderer, ytmusic-empty-state-renderer");
  const menu = first(document,"ytmusic-active-account-header-renderer, ytmusic-multi-page-menu-renderer, ytd-active-account-header-renderer, ytmusic-account-header-renderer");
  if (lists && avatar && !menu && !fixture && !face.dataset.prismOpened) {
    const trigger=face.closest("button,ytmusic-settings-button-renderer");
    if(trigger) {face.dataset.prismOpened="1";trigger.click();}
  }
  const name=label(menu?.querySelector("#account-name, #channel-title, .account-name, #channel-name"));
  return {rows:links,avatar,name:name.includes("@")?"":name.slice(0,64),pending,fragment,empty};
})()
