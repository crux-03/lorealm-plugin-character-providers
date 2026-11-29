use lorealm_plugin::{
    HttpRequest, Level, Plugin, Result,
    host::{http_fetch, log},
};
use url::Url;

static CHARHUB_BASE: &str = "https://avatars.charhub.io/avatars";
static CHARHUB_SUFFIX: &str = "chara_card_v2.png";
static BOTBOORU_DOWNLOAD: &str = "https://botbooru.com/download/png";

struct CharacterProviders;

impl Plugin for CharacterProviders {
    fn init() -> Result<Self> {
        Ok(Self)
    }

    fn import(&mut self, url: String) -> Result<Vec<u8>> {
        let url = Url::parse(&url)?;
        let Some(domain) = url.domain() else {
            return Err(format!("not a valid url: {url}").into());
        };

        let dl_url = match domain {
            "botbooru.com" => {
                log(Level::Debug, "Importing botbooru link");
                let segments: Vec<&str> = url
                    .path_segments()
                    .map(|s| s.filter(|p| !p.is_empty()).collect())
                    .unwrap_or_default();

                let u = match segments.as_slice() {
                    ["character", id, ..] => format!("{BOTBOORU_DOWNLOAD}/{id}"),
                    _ => url.to_string(),
                };
                log(Level::Debug, &format!("Formatted URL: {u}"));
                u
            }
            "chub.ai" => {
                log(Level::Debug, "Importing chub link");
                let path = url.path().replace("characters/", "");
                let u = format!("{CHARHUB_BASE}/{}/{CHARHUB_SUFFIX}", path.trim_matches('/'));
                log(Level::Debug, &format!("Formatted URL: {u}"));
                u
            }
            &_ => return Err("Not a supported domain".into()),
        };

        let result = http_fetch(&HttpRequest {
            method: "GET".to_string(),
            url: dl_url,
            headers: vec![],
            body: None,
        })?;

        log(Level::Debug, &format!("Result status: {}", result.status));

        Ok(result.body)
    }
}

lorealm_plugin::export!(CharacterProviders);
