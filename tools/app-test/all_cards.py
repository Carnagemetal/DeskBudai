# The page tests go straight to a card, whichever sub-tab holds it, so they show every card at once.
# `import all_cards` before opening a page. (sub_tabs.py checks the sub-tabs themselves.)
from playwright.sync_api import Browser
SHOW = "addEventListener('load', () => { const s = new CSSStyleSheet(); s.replaceSync('.sub-off:not(#x) { display: revert !important; }'); document.adoptedStyleSheets = [s]; })"
_new = Browser.new_page
def new_page(self, **kw):
    page = _new(self, **kw); page.add_init_script(SHOW); return page
Browser.new_page = new_page
