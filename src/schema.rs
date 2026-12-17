use serde::{Deserialize, Serialize};
use uuid::Uuid;

macro_rules! table {
    ($vis:vis enum $name:ident {
        $($variant:ident => $value:literal),* $(,)?
    }) => {
        // remap the enum
        $vis enum $name {
            $($variant),*
        }

        impl $name {
            // is_valid function
            $vis fn is_valid(name: &str) -> bool {
                [$($value),*].contains(&name)
            }
            // to_str function
            $vis fn to_str(&self) -> &'static str {
                match self {
                    $(Self::$variant => $value),*
                }
            }
        }
    };
}

table!(
    pub enum Tables {
        AccountUser => "account_user",
        AccountSession => "account_session",
        BiblePerson => "bible_person",
        BibleBook => "bible_book",
        BibleChapter => "bible_chapter",
        BibleVerse => "bible_verse",
        BibleDefinition => "bible_definition",
        BibleNote => "bible_note",
        MediaLibrary => "media_library",
        MediaMovie => "media_movie",
        MediaShow => "media_show",
        MediaEpisode => "media_episode",
        MediaArtist => "media_artist",
        MediaAlbum => "media_album",
        MediaSong => "media_song",
        PasswordEntry => "password_entry",
        StorageDirectory => "storage_dir",
        StorageFile => "storage_file",
        StorageRevision => "storage_rev",
        Workout => "workout_entry",
        WorkoutExercise => "workout_exercise",
    }
);

/*
 * User
 */
mod user {
    use crate::{unix_now, SESSION_EXPIRE};

    use super::*;

    pub const ADMIN_SCOPE: &[&str] = &[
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
    pub const USER_SCOPE: &[&str] = &[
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
    pub const DEFAULT_SCOPE: &[&str] = &[
        "ui/home",
        "ui/resume",
        "ui/projects",
        "ui/apps",
        "api/health",
        "ui/account",
        "ui/bible",
        "ui/media",
        "ui/note",
        "ui/password",
        "ui/storage",
        "ui/nutrition",
        "ui/workout",
    ];

    #[derive(Debug, Clone, Deserialize, Serialize)]
    pub struct User {
        id: Uuid,
        pub username: String,
        pub password: String,
        pub scopes: Vec<String>,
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
        pub fn new_session(&self) -> Session {
            Session {
                id: Uuid::new_v4(),
                user_id: self.id.clone(),
                created_at: unix_now(),
                expires_at: unix_now() + SESSION_EXPIRE,
            }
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
}
pub use user::*;

/*
 * Session
 */

mod session {
    use super::*;

    pub struct Session {
        pub id: Uuid,
        pub user_id: Uuid,
        // Timestamp
        pub created_at: u64,
        pub expires_at: u64,
    }
}
pub use session::*;

/*
 * Bible
 */

mod bible {
    use super::*;

    pub enum Relation {
        Father,
        Mother,
        Son,
        Daughter,
    }

    pub struct Person {
        id: Uuid,
        ancestors_id: Vec<Uuid>,
        decendents_id: Vec<Uuid>,
        name: String,
        description: String,
        born_at: String,
        died_at: String,
    }

    pub struct Book {
        id: Uuid,
        title: String,
        author: Uuid,
        written_at: String,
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

    pub struct Note {
        id: Uuid,
        user_id: Uuid,
        start_verse_id: Uuid,
        end_verse_id: Uuid,
        title: String,
        text: String,
        highlight_color: String,
    }
}
pub use bible::*;

/*
 * Media
 */

mod media {
    use super::*;

    pub enum LibraryType {
        Movies,
        Shows,
        Music,
    }

    pub struct Library {
        id: Uuid,
        ty: LibraryType,
    }

    pub struct Movie {
        id: Uuid,
        library_id: Uuid,
        file_id: Uuid,
        title: String,
    }

    pub struct Show {
        id: Uuid,
        library_id: Uuid,
        title: String,
        description: String,
        stars: String,
    }

    pub struct Episode {
        id: Uuid,
        file_id: Uuid,
        title: String,
    }

    pub struct Artist {
        id: Uuid,
        name: String,
    }

    pub struct Album {
        id: Uuid,
        library_id: Uuid,
        name: String,
    }

    pub struct Song {
        id: Uuid,
        artist_id: Uuid,
        album_id: Uuid,
        file_id: Uuid,
        title: String,
    }
}
pub use media::*;

/*
 * Password
 */

mod password {
    use super::*;

    pub struct Password {
        id: Uuid,
        namespace: String,
        username: String,
        password: String,
        url: String,
    }
}
pub use password::*;

/*
 * Storage
 */

mod storage {
    use super::*;

    /// Directory entry
    pub struct Directory {
        id: Uuid,
        /// Id of parent directory
        parent_id: Option<Uuid>,
        /// Id of symlinked directory
        symlink: Option<Uuid>,
        name: String,
        // Timestamps
        created_at: u64,
        accessed_at: u64,
        updated_at: u64,
        deleted_at: u64,
    }

    /// File entry
    pub struct File {
        id: Uuid,
        /// Id of parent directory
        dir_id: Option<Uuid>,
        /// Id of symlinked file
        symlink: Option<Uuid>,
        name: String,
        // Timestamps
        created_at: u64,
        accessed_at: u64,
        updated_at: u64,
        deleted_at: u64,
    }

    /// Revision entry
    pub struct Revision {
        id: Uuid,
        hash: [u8; 32],
        size: usize,
        // Timestamps
        created_at: u64,
        accessed_at: u64,
        updated_at: u64,
        deleted_at: u64,
    }
}
pub use storage::*;

/*
 * Workout
 */

mod workout {
    use super::*;

    pub enum ExerciseType {
        // Forearm
        // Bicep
        // Tricep
        // Chest
        // Back
        // Neck
        // Traps
        // Shoulders
        // Hamstring
        // Quads
        // Calf
    }

    pub struct Exercise {
        ty: ExerciseType,
        sets: u8,
        reps: u8,
    }

    pub struct Workout {
        id: Uuid,
        exercises: Vec<Exercise>,
        started_at: u64,
        duration: u64,
        // Timestamps
        created_at: u64,
        accessed_at: u64,
        updated_at: u64,
        deleted_at: u64,
    }
}
pub use workout::*;
