//! Jembatan Android: IR blaster (ConsumerIrManager), direktori data app,
//! multicast lock untuk SSDP, dan buka URL. Di luar Android semua stub.

#[cfg(target_os = "android")]
static FILES_DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

#[cfg(target_os = "android")]
pub fn files_dir() -> Option<std::path::PathBuf> {
    FILES_DIR.get().cloned()
}

#[cfg(not(target_os = "android"))]
pub fn files_dir() -> Option<std::path::PathBuf> {
    None
}

#[cfg(target_os = "android")]
mod imp {
    use jni::objects::{JByteArray, JClass, JIntArray, JObject, JString, JValueOwned};
    use jni::refs::Global;
    use jni::signature::{FieldSignature, RuntimeFieldSignature, RuntimeMethodSignature};
    use jni::strings::JNIString;
    use jni::{Env, JavaVM, JValue};
    use std::str::FromStr;
    use std::sync::OnceLock;

    pub type AndroidApp = winit::platform::android::activity::AndroidApp;
    type JResult<T> = Result<T, jni::errors::Error>;

    static APP: OnceLock<AndroidApp> = OnceLock::new();
    static MULTICAST_LOCK: OnceLock<Global<JObject<'static>>> = OnceLock::new();
    // shortcut: inset di-cache sekali; hitung ulang bila rotasi/split-screen perlu didukung.
    static INSETS: OnceLock<(f32, f32)> = OnceLock::new();

    pub fn init(app: AndroidApp) {
        let _ = APP.set(app.clone());
        if let Some(p) = app.internal_data_path() {
            let _ = super::FILES_DIR.set(p);
        }
        let _ = acquire_multicast_lock(&app);
    }

    fn call<'a>(
        env: &mut Env<'a>,
        obj: &JObject<'_>,
        name: &str,
        sig: &str,
        args: &[JValue<'_>],
    ) -> JResult<JValueOwned<'a>> {
        let jname = JNIString::new(name);
        let parsed = RuntimeMethodSignature::from_str(sig)?;
        env.call_method(obj, &jname, parsed.method_signature(), args)
    }

    fn call_static<'a>(
        env: &mut Env<'a>,
        cls: &JClass<'_>,
        name: &str,
        sig: &str,
        args: &[JValue<'_>],
    ) -> JResult<JValueOwned<'a>> {
        let jname = JNIString::new(name);
        let parsed = RuntimeMethodSignature::from_str(sig)?;
        env.call_static_method(cls, &jname, parsed.method_signature(), args)
    }

    fn with_jvm<T>(
        f: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> JResult<T>,
    ) -> Result<T, String> {
        let app = APP.get().ok_or("app Android belum siap")?;
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as _) };
        let mut out: Option<Result<T, String>> = None;
        vm.attach_current_thread(|env| -> JResult<()> {
            let activity =
                unsafe { JObject::from_raw(env, app.activity_as_ptr() as jni::sys::jobject) };
            match f(env, &activity) {
                Ok(v) => out = Some(Ok(v)),
                Err(e) => {
                    // Baca pesan exception Java (mis. SecurityException) supaya
                    // pengguna melihat penyebabnya. Exception harus dibersihkan
                    // dulu sebelum memanggil method Java lagi.
                    let mut detail = e.to_string();
                    if let Some(ex) = env.exception_occurred() {
                        env.exception_clear();
                        if let Ok(v) = call(env, &ex, "toString", "()Ljava/lang/String;", &[]) {
                            if let Ok(obj) = v.l() {
                                if !obj.is_null() {
                                    let js = unsafe {
                                        JString::from_raw(env, obj.into_raw())
                                    };
                                    detail = format!("{js}");
                                }
                            }
                        }
                    }
                    out = Some(Err(detail));
                }
            }
            Ok(())
        })
        .map_err(|e| e.to_string())?;
        match out {
            Some(r) => r,
            None => Err("jni gagal".to_string()),
        }
    }

    fn service<'a>(
        env: &mut Env<'a>,
        activity: &JObject<'_>,
        name: &str,
    ) -> JResult<JObject<'a>> {
        let key = JString::new(env, name)?;
        call(
            env,
            activity,
            "getSystemService",
            "(Ljava/lang/String;)Ljava/lang/Object;",
            &[JValue::Object(&key)],
        )?
        .l()
    }

    fn acquire_multicast_lock(app: &AndroidApp) -> Result<(), String> {
        let _ = app;
        with_jvm(|env, activity| {
            let wifi = service(env, activity, "wifi")?;
            let tag = JString::new(env, "SmartRemotePlus")?;
            let lock = call(
                env,
                &wifi,
                "createMulticastLock",
                "(Ljava/lang/String;)Landroid/net/wifi/WifiManager$MulticastLock;",
                &[JValue::Object(&tag)],
            )?
            .l()?;
            call(env, &lock, "setReferenceCounted", "(Z)V", &[JValue::Bool(false)])?;
            call(env, &lock, "acquire", "()V", &[])?;
            let global = env.new_global_ref(&lock)?;
            let _ = MULTICAST_LOCK.set(global);
            Ok(())
        })
    }

    /// Inset status bar + navigation bar (dan cutout) dalam dp, supaya konten
    /// tidak tertutup jam/poni atau gestur bawah. Di-cache setelah nilainya valid.
    pub fn insets() -> (f32, f32) {
        if let Some(v) = INSETS.get() {
            return *v;
        }
        let v = with_jvm(|env, activity| {
            let res = call(env, activity, "getResources", "()Landroid/content/res/Resources;", &[])?.l()?;
            let dm = call(env, &res, "getDisplayMetrics", "()Landroid/util/DisplayMetrics;", &[])?.l()?;
            let f_sig = RuntimeFieldSignature::from_str("F")?;
            let density = env
                .get_field(&dm, &JNIString::new("density"), FieldSignature::from(&f_sig))?
                .f()?
                .max(1.0);
            let win = call(env, activity, "getWindow", "()Landroid/view/Window;", &[])?.l()?;
            let decor = call(env, &win, "getDecorView", "()Landroid/view/View;", &[])?.l()?;
            let wi = call(env, &decor, "getRootWindowInsets", "()Landroid/view/WindowInsets;", &[])?.l()?;
            if wi.is_null() {
                return Ok((0.0, 0.0));
            }
            let types_cls = env.find_class(&JNIString::new("android/view/WindowInsets$Type"))?;
            let bars = call_static(env, &types_cls, "systemBars", "()I", &[])?.i()?;
            let cut = call_static(env, &types_cls, "displayCutout", "()I", &[])?.i()?;
            let ins = call(
                env,
                &wi,
                "getInsets",
                "(I)Landroid/graphics/Insets;",
                &[JValue::Int(bars | cut)],
            )?
            .l()?;
            if ins.is_null() {
                return Ok((0.0, 0.0));
            }
            let i_sig = RuntimeFieldSignature::from_str("I")?;
            let top = env.get_field(&ins, &JNIString::new("top"), FieldSignature::from(&i_sig))?.i()? as f32 / density;
            let bottom = env.get_field(&ins, &JNIString::new("bottom"), FieldSignature::from(&i_sig))?.i()? as f32 / density;
            Ok((top, bottom))
        })
        .unwrap_or((0.0, 0.0));
        if v.0 > 0.0 || v.1 > 0.0 {
            let _ = INSETS.set(v);
        }
        v
    }

    /// Probe menyeluruh sekali jalan: feature flag PackageManager,
    /// keberadaan ConsumerIrManager, hasIrEmitter, dan carrier frequencies.
    /// `true` bila feature atau hasIrEmitter mendukung — sebagian OEM (Xiaomi)
    /// bisa melaporkan hasIrEmitter=false walau hardware-nya ada; transmit
    /// dibiarkan dicoba dan errornya ditampilkan ke pengguna.
    pub fn probe() -> (bool, String) {
        let r = with_jvm(|env, activity| {
            let mut parts: Vec<String> = Vec::new();
            let mut feature = false;
            match call(env, activity, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[]) {
                Ok(pmval) => match pmval.l() {
                    Ok(pm) => match JString::new(env, "android.hardware.consumerir") {
                        Ok(feat) => match call(env, &pm, "hasSystemFeature", "(Ljava/lang/String;)Z", &[JValue::Object(&feat)]) {
                            Ok(v) => match v.z() {
                                Ok(z) => {
                                    feature = z;
                                    parts.push(format!("feature={z}"));
                                }
                                Err(e) => parts.push(format!("feature=ERR {e}")),
                            },
                            Err(e) => parts.push(format!("feature=ERR {e}")),
                        },
                        Err(e) => parts.push(format!("feature=ERR {e}")),
                    },
                    Err(e) => parts.push(format!("pm=ERR {e}")),
                },
                Err(e) => parts.push(format!("pm=ERR {e}")),
            }
            let mut ir = false;
            match service(env, activity, "consumer_ir") {
                Ok(mgr) => {
                    if mgr.is_null() {
                        parts.push("mgr=null".to_string());
                    } else {
                        // Method platform: ConsumerIrManager.hasIrEmitter().
                        match call(env, &mgr, "hasIrEmitter", "()Z", &[]) {
                            Ok(v) => match v.z() {
                                Ok(z) => {
                                    ir = z;
                                    parts.push(format!("emitter={z}"));
                                }
                                Err(e) => parts.push(format!("emitter=ERR {e}")),
                            },
                            Err(e) => parts.push(format!("emitter=ERR {e}")),
                        }
                        match call(
                            env,
                            &mgr,
                            "getCarrierFrequencies",
                            "()[Landroid/hardware/ConsumerIrManager$CarrierFrequencyRange;",
                            &[],
                        ) {
                            Ok(v) => match v.l() {
                                Ok(arr) if !arr.is_null() => parts.push("carriers=ok".to_string()),
                                Ok(_) => parts.push("carriers=null".to_string()),
                                Err(e) => parts.push(format!("carriers=ERR {e}")),
                            },
                            Err(e) => parts.push(format!("carriers=ERR {e}")),
                        }
                    }
                }
                Err(e) => parts.push(format!("mgr=ERR {e}")),
            }
            Ok((feature || ir, parts.join(" ")))
        });
        r.unwrap_or_else(|e| (false, format!("jni=ERR {e}")))
    }

    pub fn supported() -> bool {
        probe().0
    }

    pub fn transmit(freq_hz: i32, pattern: &[i32]) -> Result<(), String> {
        with_jvm(|env, activity| {
            let mgr = service(env, activity, "consumer_ir")?;
            if mgr.is_null() {
                return Err(jni::errors::Error::NullPtr("consumer_ir manager"));
            }
            let arr = JIntArray::new(env, pattern.len())?;
            arr.set_region(env, 0, pattern)?;
            call(
                env,
                &mgr,
                "transmit",
                "(I[I)V",
                &[JValue::Int(freq_hz), JValue::Object(&arr)],
            )?;
            Ok(())
        })
    }

    /// Salin APK hasil unduhan ke Downloads via MediaStore, lalu buka
    /// installer sistem dari dalam aplikasi (bukan browser).
    pub fn install_apk(path: &std::path::Path) -> Result<(), String> {
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;

        fn put(env: &mut Env<'_>, values: &JObject<'_>, key: &str, value: &str) -> JResult<()> {
            let k = JString::new(env, key)?;
            let v = JString::new(env, value)?;
            call(env, values, "put", "(Ljava/lang/String;Ljava/lang/String;)V", &[
                JValue::Object(&k),
                JValue::Object(&v),
            ])?;
            Ok(())
        }

        // Android 8+: tanpa izin "Install unknown apps" startActivity ke
        // package installer ditolak. Buka halaman izin aplikasi ini dulu.
        let need_permission = with_jvm(|env, activity| {
            let pm = call(env, activity, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[])?.l()?;
            if call(env, &pm, "canRequestPackageInstalls", "()Z", &[])?.z()? {
                return Ok(false);
            }
            let pkg = call(env, activity, "getPackageName", "()Ljava/lang/String;", &[])?.l()?;
            let pkg_s = unsafe { JString::from_raw(env, pkg.into_raw()) };
            let uri_cls = env.find_class(&JNIString::new("android/net/Uri"))?;
            let pkg_uri = JString::new(env, &format!("package:{pkg_s}"))?;
            let uri = call_static(env, &uri_cls, "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[JValue::Object(&pkg_uri)])?.l()?;
            let intent_cls = env.find_class(&JNIString::new("android/content/Intent"))?;
            let action = JString::new(env, "android.settings.MANAGE_UNKNOWN_APP_SOURCES")?;
            let ctor = RuntimeMethodSignature::from_str("(Ljava/lang/String;Landroid/net/Uri;)V")?;
            let intent = env.new_object(&intent_cls, ctor.method_signature(), &[JValue::Object(&action), JValue::Object(&uri)])?;
            call(env, activity, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?;
            Ok(true)
        })?;
        if need_permission {
            return Err("Aktifkan izin Install unknown apps lalu tekan Install lagi".to_string());
        }

        with_jvm(|env, activity| {
            let resolver = call(env, activity, "getContentResolver", "()Landroid/content/ContentResolver;", &[])?.l()?;
            let downloads_cls = env.find_class(&JNIString::new("android/provider/MediaStore$Downloads"))?;
            let field_sig = RuntimeFieldSignature::from_str("Landroid/net/Uri;")?;
            let collection = env
                .get_static_field(&downloads_cls, &JNIString::new("EXTERNAL_CONTENT_URI"), FieldSignature::from(&field_sig))?
                .l()?;
            let values_cls = env.find_class(&JNIString::new("android/content/ContentValues"))?;
            let ctor = RuntimeMethodSignature::from_str("()V")?;
            let values = env.new_object(&values_cls, ctor.method_signature(), &[])?;
            // Kolom MediaStore adalah `_display_name` (MediaColumns.DISPLAY_NAME).
            put(env, &values, "_display_name", "SmartRemotePlus-android.apk")?;
            put(env, &values, "mime_type", "application/vnd.android.package-archive")?;
            put(env, &values, "relative_path", "Download")?;
            let uri = call(
                env,
                &resolver,
                "insert",
                "(Landroid/net/Uri;Landroid/content/ContentValues;)Landroid/net/Uri;",
                &[JValue::Object(&collection), JValue::Object(&values)],
            )?
            .l()?;
            if uri.is_null() {
                return Err(jni::errors::Error::NullPtr("Downloads insert returned null"));
            }
            let out = call(env, &resolver, "openOutputStream", "(Landroid/net/Uri;)Ljava/io/OutputStream;", &[JValue::Object(&uri)])?.l()?;
            for chunk in bytes.chunks(65_536) {
                let arr = JByteArray::new(env, chunk.len())?;
                // jbyte == i8; potongan APK adalah byte mentah.
                let signed: &[i8] = unsafe { std::slice::from_raw_parts(chunk.as_ptr() as *const i8, chunk.len()) };
                arr.set_region(env, 0, signed)?;
                call(env, &out, "write", "([B)V", &[JValue::Object(&arr)])?;
            }
            call(env, &out, "close", "()V", &[])?;

            let intent_cls = env.find_class(&JNIString::new("android/content/Intent"))?;
            let action = JString::new(env, "android.intent.action.VIEW")?;
            let ctor = RuntimeMethodSignature::from_str("(Ljava/lang/String;)V")?;
            let intent = env.new_object(&intent_cls, ctor.method_signature(), &[JValue::Object(&action)])?;
            let mime = JString::new(env, "application/vnd.android.package-archive")?;
            let intent = call(
                env,
                &intent,
                "setDataAndType",
                "(Landroid/net/Uri;Ljava/lang/String;)Landroid/content/Intent;",
                &[JValue::Object(&uri), JValue::Object(&mime)],
            )?
            .l()?;
            // FLAG_GRANT_READ_URI_PERMISSION agar installer sistem boleh membaca URI ini.
            call(env, &intent, "addFlags", "(I)Landroid/content/Intent;", &[JValue::Int(1)])?;
            call(env, activity, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?;
            Ok(())
        })
    }

    pub fn open_url(url: &str) {
        let _ = with_jvm(|env, activity| {
            let uri_name = JNIString::new("android/net/Uri");
            let uri_cls = env.find_class(&uri_name)?;
            let url_s = JString::new(env, url)?;
            let uri = call_static(
                env,
                &uri_cls,
                "parse",
                "(Ljava/lang/String;)Landroid/net/Uri;",
                &[JValue::Object(&url_s)],
            )?
            .l()?;
            let intent_name = JNIString::new("android/content/Intent");
            let intent_cls = env.find_class(&intent_name)?;
            let action = JString::new(env, "android.intent.action.VIEW")?;
            let ctor_sig =
                RuntimeMethodSignature::from_str("(Ljava/lang/String;Landroid/net/Uri;)V")?;
            let intent = env.new_object(
                &intent_cls,
                ctor_sig.method_signature(),
                &[JValue::Object(&action), JValue::Object(&uri)],
            )?;
            call(
                env,
                activity,
                "startActivity",
                "(Landroid/content/Intent;)V",
                &[JValue::Object(&intent)],
            )?;
            Ok(())
        });
    }
}

#[cfg(target_os = "android")]
pub fn init(app: imp::AndroidApp) {
    imp::init(app);
}

#[cfg(target_os = "android")]
pub fn insets() -> (f32, f32) {
    imp::insets()
}

#[cfg(not(target_os = "android"))]
pub fn insets() -> (f32, f32) {
    (0.0, 0.0)
}

#[cfg(target_os = "android")]
pub fn ir_supported() -> bool {
    imp::supported()
}

#[cfg(target_os = "android")]
pub fn ir_probe() -> (bool, String) {
    imp::probe()
}

#[cfg(target_os = "android")]
pub fn ir_transmit(freq_hz: i32, pattern: &[i32]) -> Result<(), String> {
    imp::transmit(freq_hz, pattern)
}

#[cfg(target_os = "android")]
pub fn open_url(url: &str) {
    imp::open_url(url);
}

#[cfg(target_os = "android")]
pub fn install_apk(path: &std::path::Path) -> Result<(), String> {
    imp::install_apk(path).map_err(|e| crate::i18n::tr(&e).to_string())
}

#[cfg(not(target_os = "android"))]
pub fn ir_supported() -> bool {
    false
}

#[cfg(not(target_os = "android"))]
pub fn ir_probe() -> (bool, String) {
    (false, "not android".to_string())
}

#[cfg(not(target_os = "android"))]
pub fn ir_transmit(_freq_hz: i32, _pattern: &[i32]) -> Result<(), String> {
    Err("IR hanya tersedia di Android".to_string())
}

#[cfg(not(target_os = "android"))]
pub fn open_url(_url: &str) {}

#[cfg(not(target_os = "android"))]
pub fn install_apk(_path: &std::path::Path) -> Result<(), String> {
    Err("install APK hanya di Android".to_string())
}
