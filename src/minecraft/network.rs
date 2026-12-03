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

/// Official Mojang hosts plus the Fabric and Quilt metadata/maven hosts used
/// by loader profiles. Every one of these is documented in docs/network.md.
pub(super) fn allowed_download(url: &reqwest::Url) -> bool {
    official_url(url)
        || (url.scheme() == "https"
            && matches!(
                url.host_str().unwrap_or_default(),
                "meta.fabricmc.net"
                    | "maven.fabricmc.net"
                    | "meta.quiltmc.org"
                    | "maven.quiltmc.org"
                    | "maven.minecraftforge.net"
                    | "maven.neoforged.net"
            ))
}

pub(super) fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent("CleopatraLauncher/0.1.0 (Minecraft Java launcher)")
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if allowed_download(attempt.url()) {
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

    #[test]
    fn allows_only_the_loader_cdn_hosts_for_loader_files() {
        assert!(allowed_download(
            &reqwest::Url::parse(
                "https://maven.fabricmc.net/net/fabricmc/fabric-loader/0.15/x.jar"
            )
            .expect("URL")
        ));
        assert!(allowed_download(
            &reqwest::Url::parse("https://meta.quiltmc.org/v3/versions/loader/1.20.4")
                .expect("URL")
        ));
        assert!(!allowed_download(
            &reqwest::Url::parse("https://example.com/x.jar").expect("URL")
        ));
    }
}
