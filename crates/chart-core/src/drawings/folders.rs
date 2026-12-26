//! Folders for drawings, one inside another.
//!
//! A folder is not a thing of its own. Each drawing keeps the path of its
//! folder: the names from the top folder down, and for each folder if it
//! is hidden and if it is locked. So a folder is there while a drawing is
//! in it, and folders go along with undo and with the saved file.

use super::*;

/// The path of a folder: for each level its name, if it is hidden and if
/// it is locked. Empty: in no folder.
pub type Path = Vec<(String, bool, bool)>;

/// The most levels of folders, one inside another.
pub const MOST_LEVELS: usize = 8;
/// The longest name of one folder, in letters.
pub const LONGEST_NAME: usize = 40;

/// True for a path a file may hold: at most 8 levels, and each name 1 to
/// 40 letters with no `/`, no space at either end and no control letters.
pub fn valid(path: &Path) -> bool {
    path.len() <= MOST_LEVELS
        && path.iter().all(|(name, _, _)| {
            !name.is_empty()
                && name.chars().count() <= LONGEST_NAME
                && name.trim() == name
                && !name.contains('/')
                && !name.chars().any(char::is_control)
        })
}

/// A path as the user types it: names with `/` between them, like
/// `London/Breakouts`. An empty text is no folder.
fn parse(text: &str) -> Result<Path, String> {
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    let path: Path = text
        .split('/')
        .map(|name| (name.trim().to_string(), false, false))
        .collect();
    if !valid(&path) {
        return Err(format!(
            "Use up to {MOST_LEVELS} folder names with / between them. Each name has 1 to {LONGEST_NAME} letters."
        ));
    }
    Ok(path)
}

/// True if `path` is `parent` or a folder inside it. Only the names count.
fn under(path: &Path, parent: &Path) -> bool {
    path.len() >= parent.len() && path.iter().zip(parent).all(|(a, b)| a.0 == b.0)
}

impl Drawing {
    /// True when its folder, or a folder around it, is hidden.
    pub fn folder_hidden(&self) -> bool {
        self.folder.iter().any(|part| part.1)
    }

    /// True when its folder, or a folder around it, is locked.
    pub fn folder_locked(&self) -> bool {
        self.folder.iter().any(|part| part.2)
    }
}

impl Chart {
    /// Change folders. One undo takes the change back.
    ///
    /// With `index` 0 or more, `action` is "move" and the drawing at that
    /// place goes into the folder `to`. An empty `to` takes it out of all
    /// folders.
    ///
    /// With `index` -1, the folder `from` changes: "hide" hides it or shows
    /// it again, "lock" locks it or unlocks it, and "move" gives it the new
    /// path `to`, with all that is in it. That renames it, or puts it into
    /// another folder. Paths are full paths, so two folders with the same
    /// name in two places stay apart.
    ///
    /// Returns a message for the user when nothing could change.
    pub fn edit_folder(
        &mut self,
        index: i32,
        from: &str,
        to: &str,
        action: &str,
    ) -> Result<(), String> {
        if self.read_only() {
            return Err("This chart can not be changed.".into());
        }
        let source = parse(from)?;
        let mut dest = parse(to)?;
        let single = index >= 0;
        if single && (index as usize >= self.drawings.len() || action != "move") {
            return Err("Choose a drawing.".into());
        }
        if !single && source.is_empty() {
            return Err("Choose a folder.".into());
        }
        if action == "move" {
            if !single && (dest.is_empty() || under(&dest, &source)) {
                return Err("Type a new name. A folder can not go into itself.".into());
            }
            for drawing in &self.drawings {
                if !single && under(&drawing.folder, &dest) {
                    return Err("A folder with that name is there already.".into());
                }
                // A folder that is there already keeps its hidden and locked state.
                for (a, b) in dest.iter_mut().zip(&drawing.folder) {
                    if a.0 != b.0 {
                        break;
                    }
                    a.1 = b.1;
                    a.2 = b.2;
                }
            }
        }
        let mut changes = Vec::new();
        for (i, drawing) in self.drawings.iter().enumerate() {
            let skip = if single {
                i != index as usize
            } else {
                !under(&drawing.folder, &source)
            };
            if skip {
                continue;
            }
            let mut path = drawing.folder.clone();
            if single {
                path = dest.clone();
            } else {
                let level = source.len() - 1;
                match action {
                    "hide" => path[level].1 = !path[level].1,
                    "lock" => path[level].2 = !path[level].2,
                    "move" => {
                        // The folder keeps its own hidden and locked state.
                        let mut target = dest.clone();
                        if let Some(node) = target.last_mut() {
                            node.1 = path[level].1;
                            node.2 = path[level].2;
                        }
                        target.extend_from_slice(&path[source.len()..]);
                        if !valid(&target) {
                            return Err(format!(
                                "That would put folders more than {MOST_LEVELS} levels deep."
                            ));
                        }
                        path = target;
                    }
                    _ => return Err("Unknown folder action.".into()),
                }
            }
            if path != drawing.folder {
                changes.push((i, path));
            }
        }
        if changes.is_empty() {
            return Err("Nothing changed. Choose another folder.".into());
        }
        self.drawing_end(true);
        self.remember_drawings();
        self.drawing_hover = None;
        self.drawing_look_try = None;
        for (i, path) in changes {
            self.drawings[i].folder = path;
        }
        // A drawing that went into a hidden folder can not stay selected.
        if self
            .selected_drawing()
            .is_some_and(|drawing| drawing.folder_hidden())
        {
            self.drawing_selected = None;
        }
        self.dirty = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_hide_lock_move_and_undo_keep_each_drawing_as_it_was() {
        let mut chart = Chart::new(900., 600., 1.);
        let point = Anchor { time: 0, price: 1. };
        let a = Drawing::checked(DrawingKind::Horizontal, point, point).unwrap();
        let mut b = a.clone();
        b.hidden = true;
        b.only_bars = vec![60000];
        chart.set_drawings(vec![a, b]);
        chart.edit_folder(0, "", "Plan/Entry", "move").unwrap();
        chart.edit_folder(1, "", "Plan", "move").unwrap();
        chart.edit_folder(-1, "Plan", "", "hide").unwrap();
        assert!(!chart.drawing_shown(0));
        assert!(!chart.pick_drawing_row(0, ListAction::Select));
        assert!(chart.selected_drawing().is_none());
        chart.edit_folder(-1, "Plan", "", "hide").unwrap();
        assert!(chart.drawing_shown(0) && !chart.drawing_shown(1));
        assert_eq!(chart.drawings[1].only_bars, [60000]);
        chart.edit_folder(-1, "Plan", "", "lock").unwrap();
        assert!(chart.drawing_fixed(&chart.drawings[0]) && !chart.drawings[0].locked);
        assert!(
            chart
                .edit_folder(-1, "Plan", "Plan/Entry/Loop", "move")
                .is_err()
        );
        chart.edit_folder(-1, "Plan", "New", "move").unwrap();
        assert_eq!(chart.drawings[0].folder[0].0, "New");
        assert!(chart.drawings[0].folder[0].2, "the folder stays locked");
        assert!(chart.undo_drawing());
        assert_eq!(chart.drawings[0].folder[0].0, "Plan");
    }

    #[test]
    fn a_drawing_that_joins_a_hidden_folder_is_hidden_too() {
        let mut chart = Chart::new(900., 600., 1.);
        let point = Anchor { time: 0, price: 1. };
        let a = Drawing::checked(DrawingKind::Horizontal, point, point).unwrap();
        chart.set_drawings(vec![a.clone(), a]);
        chart.edit_folder(0, "", "Plan", "move").unwrap();
        chart.edit_folder(-1, "Plan", "", "hide").unwrap();
        assert!(chart.pick_drawing_row(1, ListAction::Lock));
        chart.edit_folder(1, "", " Plan ", "move").unwrap();
        assert!(chart.drawings[1].folder_hidden());
        assert!(
            chart.edit_folder(1, "", "Plan", "move").is_err(),
            "nothing changed"
        );
        assert!(chart.edit_folder(1, "", "a//b", "move").is_err());
        assert!(
            chart
                .edit_folder(1, "", &["x"; 9].join("/"), "move")
                .is_err()
        );
        chart.edit_folder(1, "", "", "move").unwrap();
        assert!(chart.drawings[1].folder.is_empty());
        assert!(chart.drawings[1].locked);
    }
}
