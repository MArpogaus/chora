//! What the person reads when a choice of the settings is not saved: one
//! of the shared settings, which every look changes by
//! [`crate::rows::Change::apply`], or one of a look by a key.

use std::{
    io::{Error, ErrorKind},
    path::Path,
};

use chora_scene::ipc::RpcError;
use serde_json::{Value, json};

use crate::{
    notice::{self, Notice, Urgency},
    runtime::Runtime,
    words::{Language, Word},
};

/// The key of the data of the error: the number that the system gave.
const CODE: &str = "os_error";

/// The data of an error with the number `code` of the system.
pub(crate) fn cause(code: i32) -> Value {
    json!({ CODE: code })
}

/// The error of a settings file that the system does not read or write.
pub(crate) fn error(path: &Path, err: &Error) -> RpcError {
    RpcError {
        data: err.raw_os_error().map(cause),
        ..RpcError::rejected(format!("{}: {err}", path.display()))
    }
}

/// Why a setting is not saved, in the words of the person: the cause, else
/// the message of the error.
fn reason(err: &RpcError, language: Language) -> &str {
    let code = err.data.as_ref().and_then(|data| data[CODE].as_i64());
    let kind = code
        .and_then(|code| i32::try_from(code).ok())
        .map(|code| Error::from_raw_os_error(code).kind());
    match kind {
        Some(ErrorKind::StorageFull | ErrorKind::QuotaExceeded) => {
            Word::NotSavedFull.text(language)
        }
        Some(ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem) => {
            Word::NotSavedRight.text(language)
        }
        _ => &err.message,
    }
}

/// Tells the person that a choice is not saved, once for each cause in a
/// row: a key that repeats shows one notice. After a choice that is saved
/// the same cause is told again.
pub fn tell_unsaved<A>(rt: &mut Runtime<A>, saved: &Result<Value, RpcError>) {
    let Err(err) = saved else {
        rt.unsaved = None;
        return;
    };
    if rt.unsaved.as_ref() == Some(err) {
        return;
    }
    let language = Language::of_session();
    let shown = Notice {
        app: "settings",
        icon: "",
        summary: Word::NotSaved.text(language),
        body: reason(err, language),
        expire_ms: -1,
        urgency: Urgency::Normal,
    };
    if notice::show_or_log(&mut rt.conn, None, &shown).is_some() {
        rt.unsaved = Some(err.clone());
    }
}
