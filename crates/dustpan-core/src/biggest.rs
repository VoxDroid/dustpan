//! What takes the most space in a folder, whether it can be cleaned or not.

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde::Serialize;

use crate::disk::{Disk, Entry, Link};
use crate::watch::{Progress, Watch, pool};

/// Smaller files only count in their folder.
pub const SMALL_FILE: u64 = 1 << 20;

/// What sort of file something is, told by its ending.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    Video,
    Pictures,
    Sound,
    Programs,
    Archives,
    Disks,
    Documents,
    Code,
}

/// The sorts and their endings, in the order of `Sort`.
const SORTS: [(Sort, &str); 8] = [
    (
        Sort::Video,
        "mp4 mkv avi mov wmv flv webm m4v mpg mpeg m2ts mts 3gp vob ogv",
    ),
    (
        Sort::Pictures,
        "jpg jpeg png gif bmp tif tiff webp heic heif avif raw cr2 cr3 nef arw dng orf rw2 psd svg ico",
    ),
    (
        Sort::Sound,
        "mp3 wav flac aac ogg oga m4a wma opus aif aiff mid midi",
    ),
    (Sort::Programs, "exe dll sys msi pyd node so lib pdb"),
    (Sort::Archives, "zip 7z rar tar gz tgz bz2 xz zst cab jar"),
    (Sort::Disks, "vhd vhdx vmdk vdi iso qcow2"),
    (
        Sort::Documents,
        "pdf doc docx xls xlsx ppt pptx odt ods odp txt rtf epub csv",
    ),
    (
        Sort::Code,
        "rs py ts tsx js jsx c cpp cc h hpp cs java kt go rb php swift lua sh ps1 sql json toml yaml yml \
         xml html htm css md",
    ),
];

/// Bytes of each sort.
type Sorted = [u64; 8];

/// Which place in `SORTS` a file belongs to. Looks at the name only, without
/// making anything.
fn sort_of(name: &str) -> Option<usize> {
    let (_, ending) = name.rsplit_once('.')?;
    let mut small = [0u8; 8];
    let small = small.get_mut(..ending.len())?;
    small.copy_from_slice(ending.as_bytes());
    small.make_ascii_lowercase();
    let ending = std::str::from_utf8(small).ok()?;
    SORTS
        .iter()
        .position(|(_, endings)| endings.split_ascii_whitespace().any(|known| known == ending))
}

/// The sort that has more than 60 % of the bytes.
fn mostly(sorted: &Sorted, size: u64) -> Option<Sort> {
    let (at, &most) = sorted.iter().enumerate().max_by_key(|(_, bytes)| **bytes)?;
    (u128::from(most) * 10 > u128::from(size) * 6).then(|| SORTS[at].0)
}

#[derive(Debug)]
struct Node {
    name: Box<str>,
    size: u64,
    folder: bool,
    mostly: Option<Sort>,
    /// Folders in here, itself included, that could not be read.
    locked: u64,
    parent: u32,
    children: Vec<u32>,
}

/// The folders of one folder, with their large files. Kept in one list, so that
/// millions of files cost little and any folder can be asked for afterwards.
#[derive(Debug)]
pub struct Tree {
    nodes: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeView {
    pub id: u32,
    pub name: String,
    pub size: u64,
    pub folder: bool,
    pub locked: u64,
    pub has_children: bool,
    /// Set when one sort of file has more than 60 % of the bytes.
    pub mostly: Option<Sort>,
}

/// One line of `top`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub level: usize,
    pub name: String,
    pub size: u64,
    pub folder: bool,
}

#[derive(Debug)]
pub enum TreeError {
    Cancelled,
    /// The folder itself cannot be read.
    Io(io::Error),
}

impl std::fmt::Display for TreeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TreeError::Cancelled => f.write_str("stopped"),
            TreeError::Io(error) => f.write_str(&crate::strerror(error)),
        }
    }
}

impl std::error::Error for TreeError {}

struct Build<'a> {
    disk: &'a dyn Disk,
    watch: &'a Watch<'a>,
    /// The nodes, and next to each the bytes of each sort, which only live this long.
    nodes: Mutex<(Vec<Node>, Vec<Sorted>)>,
    stopped: AtomicBool,
}

fn node(name: &str, size: u64, folder: bool, parent: u32) -> Node {
    Node {
        name: name.into(),
        size,
        folder,
        mostly: None,
        locked: 0,
        parent,
        children: Vec::new(),
    }
}

fn add<'s>(scope: &rayon::Scope<'s>, build: &'s Build<'s>, id: u32, inside: Vec<Entry>) {
    let mut own = 0u64;
    let mut sorted = Sorted::default();
    let mut new = Vec::new();
    let mut folders = Vec::new();
    for item in inside {
        if item.link != Link::Plain {
            continue;
        }
        if item.folder {
            folders.push(item);
            continue;
        }
        own = own.saturating_add(item.size);
        let sort = sort_of(&item.name);
        if let Some(at) = sort {
            sorted[at] = sorted[at].saturating_add(item.size);
        }
        if item.size >= SMALL_FILE {
            let mut file = node(&item.name, item.size, false, id);
            file.mostly = sort.map(|at| SORTS[at].0);
            new.push(file);
        }
    }
    let below: Vec<(u32, String)> = {
        let mut both = build.nodes.lock().unwrap_or_else(PoisonError::into_inner);
        let (nodes, sorts) = &mut *both;
        nodes[id as usize].size = own;
        sorts[id as usize] = sorted;
        let push = |nodes: &mut Vec<Node>, new: Node| {
            let at = u32::try_from(nodes.len()).expect("fewer than four thousand million things");
            nodes.push(new);
            nodes[id as usize].children.push(at);
            at
        };
        for file in new {
            push(nodes, file);
        }
        let below = folders
            .into_iter()
            .map(|e| (push(nodes, node(&e.name, 0, true, id)), e.path))
            .collect();
        sorts.resize(nodes.len(), Sorted::default());
        below
    };
    for (child, path) in below {
        scope.spawn(move |scope| {
            if build.watch.cancelled() {
                build.stopped.store(true, Ordering::SeqCst);
                return;
            }
            match build.disk.list(&path) {
                Ok(inside) => {
                    count(build.watch, &path, &inside);
                    add(scope, build, child, inside);
                }
                Err(_) => {
                    build.nodes.lock().unwrap_or_else(PoisonError::into_inner).0[child as usize].locked = 1;
                }
            }
        });
    }
}

fn count(watch: &Watch, path: &str, inside: &[Entry]) {
    let files = inside.iter().filter(|e| !e.folder);
    watch.folder(path, files.clone().count() as u64, files.map(|e| e.size).sum());
}

/// The whole folder. Files under 1 MB only count in their folder.
pub fn tree(
    disk: &dyn Disk,
    root: &str,
    progress: &dyn Fn(Progress),
    cancel: &AtomicBool,
) -> Result<Tree, TreeError> {
    if cancel.load(Ordering::SeqCst) {
        return Err(TreeError::Cancelled);
    }
    let inside = disk.list(root).map_err(TreeError::Io)?;
    let watch = Watch::new(cancel);
    count(&watch, root, &inside);
    let build = Build {
        disk,
        watch: &watch,
        nodes: Mutex::new((vec![node(root, 0, true, 0)], vec![Sorted::default()])),
        stopped: AtomicBool::new(false),
    };
    let (send, receive) = mpsc::channel::<()>();
    pool().in_place_scope(|scope| {
        let build = &build;
        let done: Sender<()> = send;
        scope.spawn(move |_| {
            rayon::scope(|scope| add(scope, build, 0, inside));
            drop(done);
        });
        while matches!(
            receive.recv_timeout(Duration::from_millis(100)),
            Err(RecvTimeoutError::Timeout)
        ) {
            progress(Progress::Counts(build.watch.counts()));
        }
    });
    progress(Progress::Counts(watch.counts()));
    if build.stopped.load(Ordering::SeqCst) || watch.cancelled() {
        return Err(TreeError::Cancelled);
    }
    let (mut nodes, mut sorts) = build.nodes.into_inner().unwrap_or_else(PoisonError::into_inner);
    // A child always comes after its parent, so this adds up from the inside out.
    for at in (1..nodes.len()).rev() {
        if nodes[at].folder {
            let (size, locked, parent) = (nodes[at].size, nodes[at].locked, nodes[at].parent as usize);
            nodes[parent].size = nodes[parent].size.saturating_add(size);
            nodes[parent].locked += locked;
            let below = sorts[at];
            for (sum, more) in sorts[parent].iter_mut().zip(below) {
                *sum = sum.saturating_add(more);
            }
        }
    }
    for (node, sorted) in nodes.iter_mut().zip(&sorts).filter(|(node, _)| node.folder) {
        node.mostly = mostly(sorted, node.size);
    }
    drop(sorts);
    // Largest first, then by name: the order everything is shown in.
    for at in 0..nodes.len() {
        let mut children = std::mem::take(&mut nodes[at].children);
        children.sort_by_cached_key(|&c| {
            let n = &nodes[c as usize];
            (std::cmp::Reverse(n.size), n.name.to_lowercase(), n.name.clone())
        });
        nodes[at].children = children;
    }
    Ok(Tree { nodes })
}

impl Tree {
    pub const ROOT: u32 = 0;

    fn view(&self, id: u32) -> NodeView {
        let n = &self.nodes[id as usize];
        NodeView {
            id,
            name: n.name.to_string(),
            size: n.size,
            folder: n.folder,
            locked: n.locked,
            has_children: !n.children.is_empty(),
            mostly: n.mostly,
        }
    }

    pub fn node(&self, id: u32) -> Option<NodeView> {
        ((id as usize) < self.nodes.len()).then(|| self.view(id))
    }

    /// Largest first. Empty for a file or an unknown id.
    pub fn children(&self, id: u32) -> Vec<NodeView> {
        self.nodes
            .get(id as usize)
            .map_or_else(Vec::new, |n| n.children.iter().map(|&c| self.view(c)).collect())
    }

    /// The full path of a node.
    pub fn path(&self, mut id: u32) -> Option<String> {
        let mut names = Vec::new();
        while id != Self::ROOT {
            let n = self.nodes.get(id as usize)?;
            names.push(&*n.name);
            id = n.parent;
        }
        let root = self.nodes[0].name.to_string();
        Some(
            names
                .iter()
                .rev()
                .fold(root, |path, name| crate::paths::join(&path, name)),
        )
    }

    /// The node of a folder or large file, by its full path.
    pub fn find(&self, path: &str) -> Option<u32> {
        let root = crate::paths::key(&self.nodes[0].name);
        let wanted = crate::paths::key(path);
        if wanted == root {
            return Some(Self::ROOT);
        }
        let below = wanted.strip_prefix(&format!("{}\\", root.trim_end_matches('\\')))?;
        below.split('\\').try_fold(Self::ROOT, |at, name| {
            self.nodes[at as usize]
                .children
                .iter()
                .copied()
                .find(|&c| self.nodes[c as usize].name.to_lowercase() == name)
        })
    }

    /// Everything below `id` of at least `least` bytes.
    ///
    /// A folder that is nearly all one thing goes on one line with that thing.
    pub fn lines(&self, id: u32, least: u64) -> Vec<Line> {
        let big = |id: u32| {
            self.nodes[id as usize]
                .children
                .iter()
                .copied()
                .filter(move |&c| self.nodes[c as usize].size >= least)
        };
        let mut out = Vec::new();
        if self.nodes.get(id as usize).is_none() {
            return out;
        }
        let mut todo: Vec<(u32, usize)> = big(id).map(|c| (c, 0)).collect();
        todo.reverse();
        while let Some((mut at, level)) = todo.pop() {
            let mut name = self.nodes[at as usize].name.to_string();
            while self.nodes[at as usize].folder {
                let mut inner = big(at);
                let (Some(only), None) = (inner.next(), inner.next()) else {
                    break;
                };
                if self.nodes[at as usize].size - self.nodes[only as usize].size >= least {
                    break;
                }
                at = only;
                name = name + "\\" + &self.nodes[at as usize].name;
            }
            let n = &self.nodes[at as usize];
            out.push(Line {
                level,
                name,
                size: n.size,
                folder: n.folder,
            });
            let start = todo.len();
            todo.extend(big(at).map(|c| (c, level + 1)));
            todo[start..].reverse();
        }
        out
    }
}
