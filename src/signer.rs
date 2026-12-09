use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::thread;

use tokio::sync::{mpsc, oneshot};

use crate::version;

#[repr(C)]
struct InitCtx {
    s0: *const c_char,
    qimei: *const c_char,
    qua: *const c_char,
    uin: *const c_char,
    data_dir: *const c_char,
}

type InitFn = unsafe extern "C" fn(*const InitCtx);
type SignFn = unsafe extern "C" fn(*const c_char, *const u8, c_int, c_int, *mut u8) -> c_int;

#[unsafe(no_mangle)]
pub extern "C" fn qq_magic_napi_register(_: *mut c_void) {}

pub struct SignOutput {
    pub sign: Vec<u8>,
    pub token: Vec<u8>,
    pub extra: Vec<u8>,
}

struct SignJob {
    cmd: CString,
    src: Vec<u8>,
    seq: i32,
    reply: oneshot::Sender<Result<SignOutput, String>>,
}

#[derive(Clone)]
pub struct Signer {
    tx: mpsc::Sender<SignJob>,
}

impl Signer {
    pub async fn spawn(wrapper_path: PathBuf) -> Result<Self, String> {
        let (tx, mut rx) = mpsc::channel::<SignJob>(256);
        let (ready_tx, ready_rx) = oneshot::channel();

        thread::Builder::new()
            .name("ntqq-signer".into())
            .spawn(move || {
                let sign_fn = match load_sign_fn(&wrapper_path) {
                    Ok(f) => {
                        let _ = ready_tx.send(Ok(()));
                        f
                    }
                    Err(e) => {
                        let _ = ready_tx.send(Err(e));
                        return;
                    }
                };

                while let Some(job) = rx.blocking_recv() {
                    // Output layout: 3 x 256-byte slots [token, extra, sign], each length at [0xff].
                    let mut out_buf = [[0u8; 0x100]; 3];
                    let src_ptr = if job.src.is_empty() {
                        c"".as_ptr().cast()
                    } else {
                        job.src.as_ptr()
                    };

                    let ret = unsafe {
                        sign_fn(
                            job.cmd.as_ptr(),
                            src_ptr,
                            job.src.len() as c_int,
                            job.seq as c_int,
                            out_buf.as_mut_ptr().cast(),
                        )
                    };

                    let res = if ret != 0 {
                        Err(format!("wrapper sign returned error code {ret}"))
                    } else {
                        let slot = |b: &[u8; 0x100]| b[..b[0xff] as usize].to_vec();
                        Ok(SignOutput {
                            token: slot(&out_buf[0]),
                            extra: slot(&out_buf[1]),
                            sign: slot(&out_buf[2]),
                        })
                    };

                    let _ = job.reply.send(res);
                }
            })
            .map_err(|e| format!("failed to spawn signer thread: {e}"))?;

        ready_rx
            .await
            .map_err(|_| "signer thread exited unexpectedly during init".to_string())??;

        Ok(Self { tx })
    }

    pub async fn sign(&self, cmd: &str, src: Vec<u8>, seq: i32) -> Result<SignOutput, String> {
        let cmd = CString::new(cmd).map_err(|_| "cmd contains interior NUL byte".to_string())?;
        if src.len() > c_int::MAX as usize {
            return Err("src payload too large".into());
        }

        let (reply_tx, reply_rx) = oneshot::channel();
        self.tx
            .send(SignJob {
                cmd,
                src,
                seq,
                reply: reply_tx,
            })
            .await
            .map_err(|_| "signer worker is closed".to_string())?;

        reply_rx
            .await
            .map_err(|_| "signer worker dropped response".to_string())?
    }
}

fn load_sign_fn(wrapper_path: &Path) -> Result<SignFn, String> {
    let wrapper_path = std::path::absolute(wrapper_path)
        .map_err(|e| format!("invalid wrapper.path {}: {e}", wrapper_path.display()))?;
    let wrapper_c = CString::new(wrapper_path.as_os_str().as_bytes())
        .map_err(|_| "wrapper.path contains NUL byte".to_string())?;

    unsafe {
        // libbugly.so (needed by wrapper.node) requires gnutls symbols globally.
        let _ = libc::dlopen(
            c"libgnutls.so.30".as_ptr(),
            libc::RTLD_LAZY | libc::RTLD_GLOBAL,
        );

        let handle = libc::dlopen(wrapper_c.as_ptr(), libc::RTLD_LAZY);
        if handle.is_null() {
            let err = libc::dlerror();
            let msg = if err.is_null() {
                "unknown dlerror".into()
            } else {
                CStr::from_ptr(err).to_string_lossy()
            };
            return Err(format!("dlopen wrapper.node failed: {msg}"));
        }

        let mut base: usize = 0;
        libc::dl_iterate_phdr(Some(find_wrapper_base), (&mut base as *mut usize).cast());
        if base == 0 {
            return Err("failed to locate wrapper.node base address".into());
        }

        let init_addr = base + version::INIT_OFFSET;
        let sign_addr = base + version::SIGN_OFFSET;
        let init_fn = std::mem::transmute::<usize, InitFn>(init_addr);
        let empty = c"".as_ptr();
        let qua = CString::new(version::APP_INFO.qua).unwrap();
        let init_ctx = InitCtx {
            s0: empty,
            qimei: empty,
            qua: qua.as_ptr(),
            uin: empty,
            data_dir: empty,
        };
        init_fn(&init_ctx);

        tracing::info!(
            version = version::APP_INFO.current_version,
            path = %wrapper_path.display(),
            base = format_args!("{base:#x}"),
            init_addr = format_args!("{init_addr:#x}"),
            sign_addr = format_args!("{sign_addr:#x}"),
            "loaded wrapper.node"
        );

        Ok(std::mem::transmute::<usize, SignFn>(sign_addr))
    }
}

unsafe extern "C" fn find_wrapper_base(
    info: *mut libc::dl_phdr_info,
    _size: libc::size_t,
    data: *mut c_void,
) -> c_int {
    let info = unsafe { &*info };
    if info.dlpi_name.is_null() {
        return 0;
    }
    let name = unsafe { CStr::from_ptr(info.dlpi_name) };
    if name.to_bytes().ends_with(b"wrapper.node") {
        let base_out = unsafe { &mut *(data.cast::<usize>()) };
        *base_out = info.dlpi_addr as usize;
        return 1;
    }
    0
}
