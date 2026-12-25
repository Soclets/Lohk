//! Scripts compiled ahead of time into `.lohkc` files, and the cache that keeps them (D141, D153, D154).

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::doors::{Doors, Loaded, ScriptText};
use super::script::{Error, Limits, Script};
use crate::compile::file::{self, FileError, ToWrite};
use crate::message::{Message, Messages, Place};

/// A file's problem as the refusal a host gets.
fn refused(name: &str, error: &FileError) -> Error {
    let mut message = Message::refused(Place::default(), error.to_string()).with_why(match error {
        FileError::OtherLohk | FileError::OtherDoors => {
            "a `.lohkc` file is built by one Lohk for one host's doors; build it again with `lohk build`."
        }
        _ => "a `.lohkc` file is checked every time it's loaded, and one that doesn't pass is never run.",
    });
    name.clone_into(&mut message.file);
    Error::Refused(Messages::one(message))
}

/// trace: D141, D153. Reads, checks and compiles scripts once, for a host's doors, into the bytes of a `.lohkc`
/// file: one script, or a bundle of several, each loaded by its name with [`Script::load_compiled`].
///
/// # Errors
///
/// [`Error::Refused`] with the messages of the first script that doesn't pass checking, as loading it would give.
pub fn build(scripts: &[(&str, &str)], doors: &Doors) -> Result<Vec<u8>, Error> {
    let mut compiled = Vec::with_capacity(scripts.len());
    for &(name, source) in scripts {
        compiled.push(Script::compile_for_file(name, source, doors)?);
    }
    let to_write: Vec<ToWrite> = scripts
        .iter()
        .zip(&compiled)
        // trace: D277. A script in several files is one script, so its file holds all of them.
        .map(|(&(name, source), (compiled, whole))| ToWrite {
            name,
            source: whole.as_deref().unwrap_or(source),
            compiled,
        })
        .collect();
    Ok(file::write(&to_write, doors.file_key()))
}

/// trace: D153. The names of the scripts a `.lohkc` file holds, in order, checking that it was built by this Lohk
/// for these doors and isn't damaged.
///
/// # Errors
///
/// [`Error::Refused`] when it wasn't, or is.
pub fn names(bytes: &[u8], doors: &Doors) -> Result<Vec<String>, Error> {
    file::names(super::signing::split(bytes).0, doors.file_key()).map_err(|error| refused("the `.lohkc` file", &error))
}

/// trace: D154. A folder of compiled scripts a host keeps, so a script loaded from its text is read, checked and
/// compiled once, then loaded from the folder after that. Lohk writes nothing unless a host makes one (D11).
#[derive(Clone, Debug)]
pub struct Cache {
    folder: PathBuf,
}

impl Cache {
    /// A cache in `folder`, made when it isn't there.
    #[must_use]
    pub fn new(folder: impl AsRef<Path>) -> Cache {
        Cache { folder: folder.as_ref().to_path_buf() }
    }

    /// Where the compiled form of `source` is kept, by its text, this Lohk and the host's doors.
    fn path(&self, source: &str, doors: &Doors) -> PathBuf {
        let key = file::hash(
            [file::fingerprint().to_le_bytes().as_slice(), &doors.file_key().to_le_bytes(), source.as_bytes()]
                .concat()
                .as_slice(),
        );
        self.folder.join(format!("{key:016x}.lohkc"))
    }
}

impl Script {
    /// Reads, checks and compiles a script for a file.
    fn compile_for_file(name: &str, source: &str, doors: &Doors) -> Result<super::script::Prepared, Error> {
        match catch_unwind(AssertUnwindSafe(|| Self::prepare_for_file(name, source, doors))) {
            Ok(Ok(compiled)) => Ok(compiled),
            Ok(Err(messages)) => Err(Error::Refused(Messages { list: messages })),
            Err(_) => {
                let mut message = Message::internal("compiling a script went wrong");
                name.clone_into(&mut message.file);
                Err(Error::Stopped(message))
            }
        }
    }

    /// trace: D141, D153. Loads the script named `name` from a `.lohkc` file's bytes, a single script or a bundle,
    /// verifying it first, every time. It runs exactly as the same script loaded from its text does.
    ///
    /// # Errors
    ///
    /// [`Error::Refused`] when the file isn't one this Lohk built for these doors, is damaged, has no script of that
    /// name, or doesn't pass verifying; as [`Script::load`] once the script starts.
    pub fn load_compiled(bytes: &[u8], name: &str, doors: &Doors, limits: Limits) -> Result<Script, Error> {
        // trace: D169. A host that requires signatures loads only a file signed with its key; any other loads a
        // signed file as it is.
        let bytes = match doors.required_key() {
            Some(key) => key.check(bytes).map_err(|mut message| {
                name.clone_into(&mut message.file);
                Error::Refused(Messages::one(message))
            })?,
            None => super::signing::split(bytes).0,
        };
        let door_count = doors.shared_signatures().len();
        let read = catch_unwind(AssertUnwindSafe(|| {
            let (block, checksum) = file::script_block(bytes, name, doors.file_key())?;
            // trace: D176. The same script, byte for byte, loaded again with these doors reuses what was read and
            // verified the first time, as loading the same text again does (D58).
            if let Some(loaded) = doors.kept_file(checksum, block) {
                return Ok(loaded);
            }
            let script = file::read_block(block, door_count)?;
            let loaded = Loaded {
                source: ScriptText::InFile(script.block, script.source),
                compiled: script.compiled,
                name: Arc::from(name),
            };
            doors.keep_file(checksum, loaded.clone());
            Ok(loaded)
        }));
        let loaded = match read {
            Ok(Ok(loaded)) => loaded,
            Ok(Err(error)) => return Err(refused(name, &error)),
            Err(_) => return Err(refused(name, &FileError::Damaged("reading it went wrong"))),
        };
        Self::from_loaded(loaded, name, doors, limits, true)
    }

    /// trace: D154. Loads a script from its text through a cache of compiled scripts: from the cache when it has
    /// this text compiled for this Lohk and these doors, and from the text otherwise, keeping what it compiled for
    /// next time. A cache file that's damaged or stale is never used; the text is loaded instead and the file
    /// written again. The cache never changes what a script means.
    ///
    /// # Errors
    ///
    /// As [`Script::load`].
    pub fn load_cached(
        name: &str,
        source: &str,
        doors: &Doors,
        limits: Limits,
        cache: &Cache,
    ) -> Result<Script, Error> {
        // trace: D276. A script that uses others is kept by all their texts, so a change in any of them is seen.
        let whole = if source.lines().any(|line| line.starts_with("uses ")) {
            Self::prepare_whole(name, source, doors)
        } else {
            None
        };
        let kept_text = whole.as_deref().unwrap_or(source);
        let path = cache.path(kept_text, doors);
        if let Ok(bytes) = std::fs::read(&path)
            && let Ok(script) = Self::load_compiled(&bytes, name, doors, limits)
            && script.source_text() == kept_text
        {
            return Ok(script);
        }
        let script = Script::load(name, source, doors, limits)?;
        let bytes = file::write(
            &[ToWrite { name, source: script.source_text(), compiled: script.compiled_script() }],
            doors.file_key(),
        );
        // Written beside its place first, then moved there, so a script loading at the same time never reads half
        // of it. A cache that can't be written is only slower.
        let _ = std::fs::create_dir_all(&cache.folder);
        let partial = path.with_extension(format!("lohkc.{}", std::process::id()));
        if std::fs::write(&partial, &bytes).is_ok() && std::fs::rename(&partial, &path).is_err() {
            let _ = std::fs::remove_file(&partial);
        }
        Ok(script)
    }
}
