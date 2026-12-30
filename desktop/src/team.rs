//! The other Companions on this desktop, as the bridge tells of them, and which of them this one is joined to.

use crate::group::{self, Cell};
use crate::json::Json;

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Member {
    pub id: String,
    pub name: String,
    pub main: bool,
    /// 0xRRGGBB, or -1 for the style's own
    pub eye: i32,
    pub theme: u8,
    /// the AI that goes first on it (the bridge's name for it), and what's said under its name
    pub ai: String,
    pub label: String,
    /// its eyes stand straight up when they rest, instead of leaning
    pub upright: bool,
    /// its window: the screen's side, and whether there's a line and a shadow round it
    pub size: u16,
    pub edge: bool,
    /// it hides until it's called
    pub tuck: bool,
    /// what it does in the task group that's on
    pub part: String,
}
impl Member {
    pub fn eyes(&self) -> crate::spring::Eyes {
        let own = [0xF6F6F8, 0xFFBA38, 0xF6F6F8][self.theme.min(2) as usize];
        let c = if self.eye < 0 { own } else { self.eye };
        crate::spring::Eyes { theme: self.theme, col: ((c >> 16) as u8, (c >> 8) as u8, c as u8), upright: self.upright }
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Group {
    pub cells: Vec<Cell>,
    /// the one whose chat box they share, whether it's open, and who the next message there goes to
    pub host: String,
    pub open: bool,
    pub to: String,
    /// the bar to type in is out along the bottom of them all
    pub bar: bool,
    /// how they've been put in the chat box (by dragging), as far as that's been done
    pub order: Vec<String>,
}

/// A saved group with a job (Task Groups): its name, who's in it, and whether it's on.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Task {
    pub id: String,
    pub name: String,
    pub who: String,
    pub on: bool,
}
/// The one that this Companion is in now: the name its chat is kept under, and when it was started (seconds since 1970).
#[derive(Clone, PartialEq, Debug, Default)]
pub struct InTask {
    pub id: String,
    pub name: String,
    pub chat: String,
    pub since: u64,
    /// Only Project Animations: nothing that's just for show while it's on
    pub calm: bool,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Team {
    pub me: String,
    /// every one that's on the desktop: none if there's only this one
    pub list: Vec<Member>,
    pub groups: Vec<Group>,
    /// every task group there is, and the one it's in while that's on
    pub tasks: Vec<Task>,
    pub task: Option<InTask>,
    /// this one's Now Playing banner has been switched off
    pub no_banner: bool,
}
impl Team {
    pub fn read(v: &Json) -> Team {
        let s = |v: &Json, k: &str| v.str(k).unwrap_or("").to_string();
        let list = v.arr("list").iter().map(|m| Member {
            id: s(m, "id"),
            name: s(m, "name"),
            main: m.bool("main") == Some(true),
            eye: m.int("eye").unwrap_or(-1).clamp(-1, 0xFF_FFFF),
            theme: m.int("theme").unwrap_or(2).clamp(0, 2) as u8,
            ai: s(m, "ai"),
            label: s(m, "label"),
            upright: m.bool("upright") == Some(true),
            size: m.int("size").unwrap_or(280).clamp(160, 720) as u16,
            edge: m.bool("edge") != Some(false),
            tuck: m.bool("tuck") == Some(true),
            part: s(m, "part"),
        }).collect();
        let groups = v.arr("groups").iter().map(|g| Group {
            cells: g.arr("cells").iter().filter_map(|c| match c {
                Json::Arr(c) => match &c[..] {
                    [Json::Str(id), Json::Num(x), Json::Num(y)] => Some((id.clone(), *x as i32, *y as i32)),
                    _ => None,
                },
                _ => None,
            }).collect(),
            host: s(g, "host"),
            open: g.bool("open") == Some(true),
            to: s(g, "to"),
            bar: g.bool("bar") == Some(true),
            order: g.arr("order").iter().filter_map(|i| i.as_str()).map(String::from).collect(),
        }).collect();
        let tasks = v.arr("tasks").iter().map(|t| Task { id: s(t, "id"), name: s(t, "name"), who: s(t, "who"), on: t.bool("on") == Some(true) }).collect();
        let task = v.get("task").and_then(|t| Some(InTask { id: t.str("id")?.into(), name: s(t, "name"), chat: s(t, "chat"), since: t.int("since").unwrap_or(0).max(0) as u64, calm: t.bool("calm") == Some(true) }));
        // (the chat's name is part of a file's: nothing but letters and digits)
        let task = task.filter(|t| !t.chat.is_empty() && t.chat.len() < 80 && t.chat.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'));
        let me = s(v, "me");
        let no_banner = v.arr("no_banner").iter().any(|i| i.as_str() == Some(me.as_str()));
        Team { me, list, groups, tasks, task, no_banner }
    }
    /// The task group whose chat is in this one's box: joined to others, only the one with their box has it.
    pub fn at_task(&self) -> Option<&InTask> {
        self.task.as_ref().filter(|_| self.guest().is_none())
    }
    pub fn several(&self) -> bool {
        self.list.len() > 1
    }
    pub fn get(&self, id: &str) -> Option<&Member> {
        self.list.iter().find(|m| m.id == id)
    }
    pub fn mine(&self) -> Option<&Member> {
        self.get(&self.me)
    }
    /// The group this one is in, if it is.
    pub fn group(&self) -> Option<&Group> {
        self.groups.iter().find(|g| g.cells.len() > 1 && g.cells.iter().any(|c| c.0 == self.me))
    }
    /// It's joined to others, and has their shared chat box.
    pub fn hosting(&self) -> Option<&Group> {
        self.group().filter(|g| g.host == self.me)
    }
    /// It's joined to others, and another one has the box.
    pub fn guest(&self) -> Option<&Group> {
        self.group().filter(|g| g.host != self.me)
    }
    /// Whether the song that's playing shows here: not if it's been switched off, and of those joined together only on the
    /// main one (on the one with their box, in a group without it).
    pub fn banner_here(&self) -> bool {
        !self.no_banner && self.group().is_none_or(|g| match g.cells.iter().find(|c| self.get(&c.0).is_some_and(|m| m.main)) {
            Some(main) => main.0 == self.me,
            None => g.host == self.me,
        })
    }
    /// Those in its group: the main one always first (beside the side bar), then as they've been dragged about in the chat
    /// box, else from left to right with the top row first; and whether the next message goes to that one.
    pub fn cards(&self) -> Vec<(Member, bool)> {
        let mut l: Vec<_> = self.group().map_or(vec![], |g| g.cells.iter().filter_map(|c| Some((self.get(&c.0)?.clone(), g.to == c.0))).collect());
        let order = self.group().map(|g| g.order.as_slice()).unwrap_or_default();
        l.sort_by_key(|m| (!m.0.main, order.iter().position(|i| *i == m.0.id).unwrap_or(usize::MAX)));
        l
    }
    pub fn picked(&self) -> Option<&Member> {
        self.group().and_then(|g| self.get(&g.to))
    }
    /// Its place in the group.
    pub fn cell(&self, id: &str) -> Option<(i32, i32)> {
        self.group()?.cells.iter().find(|c| c.0 == id).map(|c| (c.1, c.2))
    }
    /// Which of its sides another is joined to: left, top, right, bottom.
    pub fn joins(&self) -> [bool; 4] {
        let (Some(g), Some((x, y))) = (self.group(), self.cell(&self.me)) else { return [false; 4] };
        let mut l = group::touches(&g.cells, (x, y));
        // (or the bar that's typed in)
        l[3] |= g.bar && y == group::floor(&g.cells);
        l
    }
    /// The others that could be joined: each group, or one that's alone, as its cells.
    pub fn others(&self) -> Vec<Vec<Cell>> {
        let mut l: Vec<Vec<Cell>> = self.groups.iter().filter(|g| !g.cells.iter().any(|c| c.0 == self.me)).map(|g| g.cells.clone()).collect();
        let groups: Vec<Vec<Cell>> = self.groups.iter().map(|g| g.cells.clone()).collect();
        l.extend(self.list.iter().filter(|m| m.id != self.me && group::of(&groups, &m.id).is_none()).map(|m| vec![(m.id.clone(), 0, 0)]));
        l
    }
}

/// "Buddy, Sprout and Panel"
pub fn and(l: Vec<String>) -> String {
    match &l[..] {
        [a @ .., z] if !a.is_empty() => format!("{} and {z}", a.join(", ")),
        l => l.concat(),
    }
}

/// The title of a Companion's window, which is how the others find it.
pub fn title(id: &str) -> String {
    if id.is_empty() || id == "desk" { "DeskBudai Windows Companion".into() } else { format!("DeskBudai Windows Companion: {id}") }
}
