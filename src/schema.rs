use serde::{Deserialize, Serialize};
use uuid::Uuid;

/*
 * User
 */

const ADMIN_SCOPE: &[&str] = &[
    "ui/home",
    "ui/resume",
    "ui/projects",
    "ui/apps",
    "api/health",
    "ui/account",
    "api/account/user",
    "api/account/session",
    "ui/bible",
    "api/bible/book",
    "api/bible/chapter",
    "api/bible/verse",
    "api/bible/definition",
    "api/bible/person",
    "api/bible/note",
    "ui/media",
    "api/media/library",
    "api/media/search",
    "ui/note",
    "ui/password",
    "api/password/entry",
    "ui/storage",
    "api/storage/dir",
    "api/storage/file",
    "api/storage/rev",
    "ui/nutrition",
    "ui/workout",
    "api/workout/exercise",
];
const DEFAULT_SCOPE: &[&str] = &[
    "ui/home",
    "ui/resume",
    "ui/projects",
    "ui/apps",
    "api/health",
    "ui/account",
    "api/account/user/read/self",
    "api/account/user/update/self",
    "api/account/session/self",
    "ui/bible",
    "api/bible/book/list",
    "api/bible/book/read",
    "api/bible/chapter/list",
    "api/bible/chapter/read",
    "api/bible/verse/list",
    "api/bible/verse/read",
    "api/bible/definition/list",
    "api/bible/definition/read",
    "api/bible/person/list",
    "api/bible/person/read",
    "api/bible/note/list",
    "api/bible/note/read",
    "ui/media",
    "api/media/library/list",
    "api/media/library/read",
    "api/media/search",
    "ui/note",
    "ui/password",
    "api/password/entry",
    "ui/storage",
    "api/storage/dir/self",
    "api/storage/file/self",
    "api/storage/rev/self",
    "ui/nutrition",
    "ui/workout",
    "api/workout/exercise",
];

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct User {
    id: Uuid,
    username: String,
    password: String,
    scopes: Vec<String>,
    // Timestamps
    created_at: u64,
    accessed_at: u64,
    updated_at: u64,
    deleted_at: u64,
}

impl User {
    pub fn has_scope(&self, scope: &str) -> bool {
        self.scopes.iter().any(|s| s == scope)
    }
    pub fn id(&self) -> &Uuid {
        &self.id
    }
}

impl Default for User {
    fn default() -> Self {
        Self {
            id: Uuid::nil(),
            username: "Guest".into(),
            password: "Guest Password".into(),
            scopes: DEFAULT_SCOPE.to_vec().iter().map(|f| f.to_string()).collect(),
            created_at: 0,
            accessed_at: 0,
            updated_at: 0,
            deleted_at: 0,
        }
    }
}

/*
 * Session
 */

/*
 * Bible
 */

pub struct Books {
    id: Uuid,
    title: String,
    author: String,
    written: String,
}

pub struct Chapter {
    id: Uuid,
    book_id: Uuid,
    number: u32,
}

pub enum Language {
    English,
}

impl Language {
    pub fn to_str(&self) -> &str {
        match self {
            Language::English => "en-us",
        }
    }
}

pub struct Verse {
    id: Uuid,
    chapter_id: Uuid,
    language: Language,
    number: u32,
    text: String,
}

pub struct Definition {
    id: Uuid,
    word_regex: String,
    description: String,
}

pub enum Relation {
    Father,
    Mother,
    Son,
    Daughter,
}

pub struct Person {
    id: Uuid,
    name: String,
    born: String,
    died: String,
    description: String,
    ancestors: String,
    decendents: String,
}

pub struct Note {
    id: Uuid,
    user_id: Uuid,
    start_verse_id: Uuid,
    end_verse_id: Uuid,
    title: String,
    text: String,
    color: String,
}

/*
 * Media
 */

pub struct Library {
    id: Uuid,
}

pub struct Movie {
    id: Uuid,
    file_id: Uuid,
    library_id: Uuid,
    title: String,
}

pub struct Show {
    id: Uuid,
    cover_file_id: Uuid,
    title: String,
    description: String,
    stars: String,
}

pub struct Music {
    id: Uuid,
    file_id: Uuid,
    library_id: Uuid,
    artist_id: Uuid,
    album_id: Uuid,
    title: String,
}

/*
 * Password
 */

pub struct Password {
    id: Uuid,
    namespace: String,
    username: String,
    password: String,
    url: String,
}

/*
 * Storage
 */

pub struct Directory {
    id: Uuid,
    parent_id: Uuid,
    name: String,
    symlink: Option<String>,
}

pub struct File {
    id: Uuid,
    dir_id: Option<Uuid>,
    name: String,
    symlink: Option<String>,
}

pub struct Revision {
    id: Uuid,
    dir_id: Option<Uuid>,
    version: u32,
    name: String,
    hash: String,
    size: usize,
}

/*
 * Workout
 */
