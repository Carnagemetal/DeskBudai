// What the page's files share. It loads before them.
"use strict";

/** A new element of class `cls` holding `kids`; a null or false one is left out. */
const elKids = (tag, cls, ...kids) => { const e = document.createElement(tag); if (cls) e.className = cls; e.append(...kids.filter((k) => k != null && k !== false)); return e; };
/** A new element of class `cls` showing `text`. */
const elText = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; };
/** Text made safe to put inside HTML. */
const esc = (t) => String(t ?? "").replace(/[&<>"]/g, (c) => ({"&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;"})[c]);
