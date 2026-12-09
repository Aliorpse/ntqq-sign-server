use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct AppInfo {
    pub os: &'static str,
    pub kernel: &'static str,
    pub vendor_os: &'static str,
    pub qua: &'static str,
    pub current_version: &'static str,
    pub misc_bitmap: i32,
    pub pt_version: &'static str,
    pub sso_version: i32,
    pub package_name: &'static str,
    pub wt_login_sdk: &'static str,
    pub app_id: i32,
    pub app_id_qr_code: i32,
    pub sub_app_id: i32,
    pub app_client_version: i32,
    pub main_sig_map: i32,
    pub sub_sig_map: i32,
    #[serde(rename = "NTLoginType")]
    pub nt_login_type: i32,
}

pub const APP_INFO: AppInfo = AppInfo {
    os: "Linux",
    kernel: "Linux",
    vendor_os: "linux",
    qua: "V1_LNX_NQ_3.2.36_55173_GW_B",
    current_version: "3.2.36-55173",
    misc_bitmap: 32764,
    pt_version: "2.0.0",
    sso_version: 19,
    package_name: "com.tencent.qq",
    wt_login_sdk: "nt.wtlogin.0.0.1",
    app_id: 1600001615,
    app_id_qr_code: 537404842,
    sub_app_id: 537404842,
    app_client_version: 55173,
    main_sig_map: 169742560,
    sub_sig_map: 0,
    nt_login_type: 1,
};

pub const INIT_OFFSET: usize = 0x691feb1;
pub const SIGN_OFFSET: usize = 0x6924dcc;
