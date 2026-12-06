use std::path::Path;

use day_platform_android::{java, jni::objects::JString};

use crate::res::str as tr;

day_platform_android::java_class! {
    CameraShare => dev.daybrite.showcase.camera.CameraShare,
    methods {
        static fn present(path: JString, save_label: JString, save_error: JString) -> jboolean,
    },
}

pub(super) fn present(path: &Path) -> bool {
    let Some(path) = path.to_str() else {
        return false;
    };
    java(|env| {
        let path = JString::from_str(env, path)?;
        let label = JString::from_str(env, tr::files_save().format())?;
        let error = JString::from_str(env, tr::camera_save_failed().format())?;
        CameraShare::present(env, &path, &label, &error)
    })
    .unwrap_or(false)
}
