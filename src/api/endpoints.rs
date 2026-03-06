pub const BASE_URL: &str = "https://otter.ai/forward/api/v1";

pub const LOGIN: &str = "/login";
pub const USER: &str = "/user";
pub const SPEECHES: &str = "/speeches";
pub const SPEECH: &str = "/speech";
pub const ADVANCED_SEARCH: &str = "/advanced_search";
pub const SPEECH_UPLOAD_PARAMS: &str = "/speech_upload_params";
pub const FINISH_SPEECH_UPLOAD: &str = "/finish_speech_upload";
pub const BULK_EXPORT: &str = "/bulk_export";
pub const MOVE_TO_TRASH: &str = "/move_to_trash_bin";
pub const SPEAKERS: &str = "/speakers";
pub const CREATE_SPEAKER: &str = "/create_speaker";
pub const FOLDERS: &str = "/folders";
pub const LIST_GROUPS: &str = "/list_groups";
pub const NOTIFICATION_SETTINGS: &str = "/get_notification_settings";
#[allow(dead_code)]
pub const SPEECH_START: &str = "/speech_start";
#[allow(dead_code)]
pub const SPEECH_FINISH: &str = "/speech_finish";

pub fn url(endpoint: &str) -> String {
    format!("{BASE_URL}{endpoint}")
}
