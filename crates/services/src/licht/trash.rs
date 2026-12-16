//! The light module's share of the trash (`crate::trash`). Its entries belong to no project: they
//! carry the nil id.

use companion_licht::{Book, Kept};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::DOC;
use crate::error::ServiceError;
use crate::session::Session;
use crate::trash::{entry_id, TrashKind, Trashed};

/// What can be deleted here, and what the list holds: a wall measured, a picture of the monitor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Wall,
    Picture,
}

impl Kind {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Kind::Wall => "ui.trash.kind.wall",
            Kind::Picture => "ui.trash.kind.picture",
        }
    }
}

pub(super) fn kind_of(what: &Kept) -> Kind {
    match what {
        Kept::Wall(_) => Kind::Wall,
        Kept::Picture(_) => Kind::Picture,
    }
}

impl Session {
    pub(crate) fn light_trash(&self) -> Vec<Trashed> {
        let gone = self.light.book.gone.iter();

        gone.map(|g| Trashed {
            project: Uuid::nil(),
            project_name: String::new(),
            kind: TrashKind::Light(kind_of(&g.what)),
            key: g.what.id().to_string(),
            label: g.what.name().to_string(),
            day: None,
            deleted: g.deleted,
            file: g.what.file().map(str::to_string),
            // Licht is on this phone only: no server will ever hold the file.
            keep_file: false,
        })
        .collect()
    }

    pub(crate) fn light_restore(&mut self, key: &str) -> Result<(), ServiceError> {
        let id = entry_id(key)?;
        self.edit_light(|book| book.restore(id))?;
        self.record_deletions();

        Ok(())
    }

    /// Forgets what is set in these projects. A document that cannot be read is an error and stays:
    /// the book is empty then, and its measurements are on this phone only.
    pub(crate) fn forget_light(&mut self, ids: &[Uuid]) -> Result<(), ServiceError> {
        if let Some(book) = self.store().load::<Book>(DOC)? {
            book.check()?;
        }

        self.edit_light(|book| {
            book.forget_projects(ids);
            Ok(())
        })
    }

    /// The trash let the file go: its entry goes too.
    pub(crate) fn light_forget(&mut self, file: &str) {
        if !self
            .light
            .book
            .gone
            .iter()
            .any(|g| g.what.file() == Some(file))
        {
            return;
        }

        let done = self.edit_light(|book| {
            book.forget(file);
            Ok(())
        });
        if let Err(e) = done {
            eprintln!("licht.yaml not written: {e}");
        }
    }
}
