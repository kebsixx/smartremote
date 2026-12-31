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
    use jni::objects::{JClass, JIntArray, JObject, JString, JValueOwned};
    use jni::refs::Global;
    use jni::signature::RuntimeMethodSignature;
    use jni::strings::JNIString;
    use jni::{Env, JavaVM, JValue};
    use std::str::FromStr;
    use std::sync::OnceLock;

    pub type AndroidApp = winit::platform::android::activity::AndroidApp;
    type JResult<T> = Result<T, jni::errors::Error>;

    static APP: OnceLock<AndroidApp> = OnceLock::new();
    static MULTICAST_LOCK: OnceLock<Global<JObject<'static>>> = OnceLock::new();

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
        let mut out: Option<JResult<T>> = None;
        vm.attach_current_thread(|env| -> JResult<()> {
            let activity =
                unsafe { JObject::from_raw(env, app.activity_as_ptr() as jni::sys::jobject) };
            let r = f(env, &activity);
            if r.is_err() {
                let _ = env.exception_clear();
            }
            out = Some(r);
            Ok(())
        })
        .map_err(|e| e.to_string())?;
        match out {
            Some(r) => r.map_err(|e| e.to_string()),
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

    pub fn supported() -> bool {
        with_jvm(|env, activity| {
            let mgr = service(env, activity, "consumer_ir")?;
            call(env, &mgr, "hasIrSupport", "()Z", &[])?.z()
        })
        .unwrap_or(false)
    }

    pub fn transmit(freq_hz: i32, pattern: &[i32]) -> Result<(), String> {
        with_jvm(|env, activity| {
            let mgr = service(env, activity, "consumer_ir")?;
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
pub fn ir_supported() -> bool {
    imp::supported()
}

#[cfg(target_os = "android")]
pub fn ir_transmit(freq_hz: i32, pattern: &[i32]) -> Result<(), String> {
    imp::transmit(freq_hz, pattern)
}

#[cfg(target_os = "android")]
pub fn open_url(url: &str) {
    imp::open_url(url);
}

#[cfg(not(target_os = "android"))]
pub fn ir_supported() -> bool {
    false
}

#[cfg(not(target_os = "android"))]
pub fn ir_transmit(_freq_hz: i32, _pattern: &[i32]) -> Result<(), String> {
    Err("IR hanya tersedia di Android".to_string())
}

#[cfg(not(target_os = "android"))]
pub fn open_url(_url: &str) {}
