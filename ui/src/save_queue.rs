use std::collections::HashMap;
use terminote_core::Note;

#[derive(Clone)]
pub struct PendingSave {
    pub note: Note,
    pub revision: u64,
    pub saving: bool,
}

/// Record the latest edit for a note. Returns true when no worker is
/// running for the note yet and the caller must start one.
pub fn enqueue(slots: &mut HashMap<u64, PendingSave>, note: Note) -> bool {
    let id = note.id;
    match slots.get_mut(&id) {
        Some(item) => {
            item.note = note;
            item.revision = item.revision.wrapping_add(1);
            if item.saving {
                false
            } else {
                item.saving = true;
                true
            }
        }
        None => {
            slots.insert(
                id,
                PendingSave {
                    note,
                    revision: 1,
                    saving: true,
                },
            );
            true
        }
    }
}

/// Drop the queue entry when the saved revision is still the newest edit.
/// Returns true when the entry was completed.
pub fn complete_if_current(
    slots: &mut HashMap<u64, PendingSave>,
    id: u64,
    revision: u64,
) -> bool {
    if slots
        .get(&id)
        .is_some_and(|item| item.revision == revision)
    {
        slots.remove(&id);
        true
    } else {
        false
    }
}

/// True when a newer edit has taken over from the given revision.
pub fn is_outdated(slots: &HashMap<u64, PendingSave>, id: u64, revision: u64) -> bool {
    slots
        .get(&id)
        .is_some_and(|item| item.revision != revision)
}

/// Settle a failed save for the given revision. Returns:
/// - Some(true): the entry is finished (a newer edit owns the queue, the
///   entry vanished, or a recovery draft kept the edit and the entry can go).
/// - Some(false): the edit could not be preserved and the entry stays so a
///   retry can be started.
/// - None: a newer edit took over and the worker should retry immediately.
pub fn finish_failed(
    slots: &mut HashMap<u64, PendingSave>,
    id: u64,
    revision: u64,
    recovered: bool,
) -> Option<bool> {
    let revision_now = slots.get(&id).map(|item| item.revision);
    match revision_now {
        None => Some(true),
        Some(item_revision) if item_revision != revision => None,
        Some(_) => {
            if recovered {
                slots.remove(&id);
                Some(true)
            } else {
                if let Some(item) = slots.get_mut(&id) {
                    item.saving = false;
                }
                Some(false)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(id: u64, body: &str) -> Note {
        let mut note = Note::default();
        note.id = id;
        note.title = "Title".into();
        note.body = body.into();
        note
    }

    #[test]
    fn enqueue_new_note_starts_a_worker_and_marks_it_saving() {
        let mut slots = HashMap::new();
        assert!(enqueue(&mut slots, note(7, "first")));
        assert!(slots[&7].saving);
        assert_eq!(slots[&7].revision, 1);
        assert_eq!(slots[&7].note.body, "first");
    }

    #[test]
    fn enqueue_while_saving_bumps_the_revision_without_a_second_worker() {
        let mut slots = HashMap::new();
        assert!(enqueue(&mut slots, note(7, "first")));
        assert!(!enqueue(&mut slots, note(7, "second")));
        assert_eq!(slots[&7].revision, 2);
        assert_eq!(slots[&7].note.body, "second");
        assert!(slots[&7].saving);
    }

    #[test]
    fn enqueue_after_a_failed_save_restarts_the_worker() {
        let mut slots = HashMap::new();
        assert!(enqueue(&mut slots, note(7, "first")));
        assert_eq!(finish_failed(&mut slots, 7, 1, false), Some(false));
        assert!(!slots[&7].saving);
        assert!(enqueue(&mut slots, note(7, "second")));
        assert!(slots[&7].saving);
    }

    #[test]
    fn completed_saves_only_drop_their_own_revision() {
        let mut slots = HashMap::new();
        assert!(enqueue(&mut slots, note(7, "first")));
        assert!(!enqueue(&mut slots, note(7, "second")));
        assert!(!complete_if_current(&mut slots, 7, 1));
        assert_eq!(slots[&7].note.body, "second");
        assert!(complete_if_current(&mut slots, 7, 2));
        assert!(!slots.contains_key(&7));
        assert!(!complete_if_current(&mut slots, 7, 2));
    }

    #[test]
    fn outdated_revisions_are_detected_for_retry() {
        let mut slots = HashMap::new();
        assert!(enqueue(&mut slots, note(7, "first")));
        assert!(!enqueue(&mut slots, note(7, "second")));
        assert!(is_outdated(&slots, 7, 1));
        assert!(!is_outdated(&slots, 7, 2));
        assert!(!is_outdated(&slots, 9, 1));
    }

    #[test]
    fn failed_save_with_a_recovery_draft_drops_the_entry() {
        let mut slots = HashMap::new();
        assert!(enqueue(&mut slots, note(7, "first")));
        assert_eq!(finish_failed(&mut slots, 7, 1, true), Some(true));
        assert!(!slots.contains_key(&7));
    }

    #[test]
    fn failed_save_without_a_recovery_draft_keeps_the_entry_for_retry() {
        let mut slots = HashMap::new();
        assert!(enqueue(&mut slots, note(7, "first")));
        assert_eq!(finish_failed(&mut slots, 7, 1, false), Some(false));
        assert!(slots.contains_key(&7));
        assert!(!slots[&7].saving);
    }

    #[test]
    fn failed_save_for_an_outdated_revision_retries_and_keeps_the_entry() {
        let mut slots = HashMap::new();
        assert!(enqueue(&mut slots, note(7, "first")));
        assert!(!enqueue(&mut slots, note(7, "second")));
        assert_eq!(finish_failed(&mut slots, 7, 1, true), None);
        assert!(slots.contains_key(&7));
        assert_eq!(slots[&7].revision, 2);
        assert!(slots[&7].saving);
    }

    #[test]
    fn failed_save_for_a_vanished_entry_reports_done() {
        let mut slots = HashMap::new();
        assert_eq!(finish_failed(&mut slots, 7, 1, false), Some(true));
    }
}
