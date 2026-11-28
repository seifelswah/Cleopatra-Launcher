pub(super) fn official_url(url: &reqwest::Url) -> bool {
    url.scheme() == "https"
        && matches!(
            url.host_str().unwrap_or_default(),
            "piston-meta.mojang.com"
                | "piston-data.mojang.com"
                | "launchermeta.mojang.com"
                | "launcher.mojang.com"
                | "libraries.minecraft.net"
                | "resources.download.minecraft.net"
        )
}

pub(super) fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if official_url(attempt.url()) {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .build()
        .map_err(|e| format!("Create Mojang HTTPS client: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_https_mojang_hosts_are_accepted() {
        assert!(official_url(
            &reqwest::Url::parse("https://libraries.minecraft.net/x.jar").expect("URL")
        ));
        assert!(!official_url(
            &reqwest::Url::parse("http://libraries.minecraft.net/x.jar").expect("URL")
        ));
        assert!(!official_url(
            &reqwest::Url::parse("https://example.com/x.jar").expect("URL")
        ));
    }
}
