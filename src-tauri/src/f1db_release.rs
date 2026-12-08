use reqwest::header::ACCEPT;
use serde::{Deserialize, Serialize};
use std::time::Duration;

const RELEASE_API_URL: &str = "https://api.github.com/repos/f1db/f1db/releases/latest";

const ARCHIVE_NAME: &str = "f1db-sqlite.zip";
const CHECKSUMS_NAME: &str = "checksums_sha256.txt";

const MAX_METADATA_BYTES: u64 = 2 * 1024 * 1024;
const MAX_CHECKSUM_BYTES: u64 = 512 * 1024;
const MAX_ARCHIVE_BYTES: u64 = 128 * 1024 * 1024;

const API_ACCEPT: &str = "application/vnd.github+json";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct F1DbRelease {
    pub source_id: String,
    pub version: String,
    pub release_name: String,
    pub published_at: String,
    pub release_url: String,
    pub archive_name: String,
    pub archive_url: String,
    pub archive_size_bytes: u64,
    pub archive_sha256: String,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    name: Option<String>,
    html_url: String,
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    size: u64,
    browser_download_url: String,
    digest: Option<String>,
}

fn build_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(format!("Apexory/{}", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(45))
        .build()
        .map_err(|error| format!("Unable to initialise F1DB release client: {error}"))
}

async fn fetch_text(
    client: &reqwest::Client,
    url: &str,
    accept: &'static str,
    max_bytes: u64,
) -> Result<String, String> {
    let mut response = client
        .get(url)
        .header(ACCEPT, accept)
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .await
        .map_err(|error| format!("Unable to contact F1DB release service: {error}"))?
        .error_for_status()
        .map_err(|error| format!("F1DB release service returned an error: {error}"))?;

    if response
        .content_length()
        .is_some_and(|length| length > max_bytes)
    {
        return Err("F1DB release response exceeds the permitted size.".into());
    }

    let mut bytes = Vec::new();

    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| format!("Unable to read F1DB release response: {error}"))?
    {
        let next_size = (bytes.len() as u64)
            .checked_add(chunk.len() as u64)
            .ok_or_else(|| "F1DB release response size overflowed.".to_string())?;

        if next_size > max_bytes {
            return Err("F1DB release response exceeds the permitted size.".into());
        }

        bytes.extend_from_slice(&chunk);
    }

    String::from_utf8(bytes)
        .map_err(|error| format!("F1DB release response is not valid UTF-8: {error}"))
}

fn validate_release_tag(tag: &str) -> Result<(), String> {
    if tag.len() < 3
        || tag.len() > 64
        || !tag.starts_with('v')
        || !tag[1..].chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '+')
        })
    {
        return Err("F1DB returned an invalid release version.".into());
    }

    Ok(())
}

fn validate_asset_url(url: &str, version: &str, filename: &str) -> Result<(), String> {
    let expected = format!("https://github.com/f1db/f1db/releases/download/{version}/{filename}");

    if url != expected {
        return Err(format!(
            "Unexpected download location for F1DB asset '{filename}'."
        ));
    }

    Ok(())
}

fn parse_sha256(value: &str) -> Result<String, String> {
    if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("The published SHA-256 checksum is malformed.".into());
    }

    Ok(value.to_ascii_lowercase())
}

fn parse_github_digest(value: &str) -> Result<String, String> {
    let (algorithm, digest) = value
        .split_once(':')
        .ok_or_else(|| "GitHub returned an invalid asset digest.".to_string())?;

    if algorithm != "sha256" {
        return Err("GitHub returned an unsupported asset digest algorithm.".into());
    }

    parse_sha256(digest)
}

fn checksum_for_asset(contents: &str, expected_filename: &str) -> Result<String, String> {
    let mut matched: Option<String> = None;

    for line in contents.lines() {
        let line = line.trim();

        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let Some((digest, filename)) = line.split_once(char::is_whitespace) else {
            continue;
        };

        let filename = filename.trim().trim_start_matches('*');

        let basename = filename
            .rsplit(|character| character == '/' || character == '\\')
            .next()
            .unwrap_or(filename);

        if basename != expected_filename {
            continue;
        }

        let digest = parse_sha256(digest)?;

        if matched.is_some() {
            return Err(format!(
                "The checksum manifest contains duplicate entries for '{expected_filename}'."
            ));
        }

        matched = Some(digest);
    }

    matched.ok_or_else(|| format!("The checksum manifest does not contain '{expected_filename}'."))
}

#[tauri::command]
pub async fn get_latest_f1db_release() -> Result<F1DbRelease, String> {
    let client = build_client()?;

    let release_json = fetch_text(&client, RELEASE_API_URL, API_ACCEPT, MAX_METADATA_BYTES).await?;

    let release: GitHubRelease = serde_json::from_str(&release_json)
        .map_err(|error| format!("Unable to parse F1DB release metadata: {error}"))?;

    if release.draft || release.prerelease {
        return Err("The F1DB release is not a stable published release.".into());
    }

    validate_release_tag(&release.tag_name)?;

    let expected_release_url = format!(
        "https://github.com/f1db/f1db/releases/tag/{}",
        release.tag_name
    );

    if release.html_url != expected_release_url {
        return Err("Unexpected F1DB release page URL.".into());
    }

    let archive = release
        .assets
        .iter()
        .find(|asset| asset.name == ARCHIVE_NAME)
        .ok_or_else(|| {
            "The latest F1DB release does not contain its SQLite archive.".to_string()
        })?;

    let checksums = release
        .assets
        .iter()
        .find(|asset| asset.name == CHECKSUMS_NAME)
        .ok_or_else(|| {
            "The latest F1DB release does not contain its checksum manifest.".to_string()
        })?;

    if archive.size == 0 || archive.size > MAX_ARCHIVE_BYTES {
        return Err("The F1DB SQLite archive has an invalid size.".into());
    }

    validate_asset_url(
        &archive.browser_download_url,
        &release.tag_name,
        ARCHIVE_NAME,
    )?;

    validate_asset_url(
        &checksums.browser_download_url,
        &release.tag_name,
        CHECKSUMS_NAME,
    )?;

    let checksum_contents = fetch_text(
        &client,
        &checksums.browser_download_url,
        "text/plain",
        MAX_CHECKSUM_BYTES,
    )
    .await?;

    let published_checksum = checksum_for_asset(&checksum_contents, ARCHIVE_NAME)?;

    let github_checksum = archive
        .digest
        .as_deref()
        .map(parse_github_digest)
        .transpose()?;

    if let Some(github_checksum) = &github_checksum {
        if github_checksum != &published_checksum {
            return Err(
                "The GitHub asset digest does not match the release checksum manifest.".into(),
            );
        }
    }

    let published_at = release
        .published_at
        .ok_or_else(|| "F1DB release publication date is missing.".to_string())?;

    Ok(F1DbRelease {
        source_id: "f1db".into(),
        version: release.tag_name.clone(),
        release_name: release.name.unwrap_or_else(|| release.tag_name),
        published_at,
        release_url: expected_release_url,
        archive_name: ARCHIVE_NAME.into(),
        archive_url: archive.browser_download_url.clone(),
        archive_size_bytes: archive.size,
        archive_sha256: published_checksum,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_HASH: &str = "07ab1ff7725546e0dccb656f374ba4503ec27d66ed4d257d377866a240d993bc";

    #[test]
    fn parses_published_checksum() {
        let contents = format!(
            "{TEST_HASH}  f1db-sqlite.zip\n\
             abcdefabcdefabcdefabcdefabcdefabcdefabcdefabcdefabcdefabcdefabcd  another.zip\n"
        );

        assert_eq!(
            checksum_for_asset(&contents, ARCHIVE_NAME).unwrap(),
            TEST_HASH
        );
    }

    #[test]
    fn parses_checksum_with_star_prefix_and_directory() {
        let contents = format!("{TEST_HASH} *release-assets/f1db-sqlite.zip\n");

        assert_eq!(
            checksum_for_asset(&contents, ARCHIVE_NAME).unwrap(),
            TEST_HASH
        );
    }

    #[test]
    fn rejects_missing_checksum() {
        let result = checksum_for_asset(
            "abcdefabcdefabcdefabcdefabcdefabcdefabcdefabcdefabcdefabcdefabcd  another.zip",
            ARCHIVE_NAME,
        );

        assert!(result.is_err());
    }

    #[test]
    fn rejects_duplicate_checksum_entries() {
        let contents = format!(
            "{TEST_HASH}  f1db-sqlite.zip\n\
             {TEST_HASH} *f1db-sqlite.zip\n"
        );

        assert!(checksum_for_asset(&contents, ARCHIVE_NAME).is_err());
    }

    #[test]
    fn rejects_malformed_sha256() {
        assert!(parse_sha256("not-a-checksum").is_err());
    }

    #[test]
    fn parses_github_sha256_digest() {
        let digest = format!("sha256:{TEST_HASH}");

        assert_eq!(parse_github_digest(&digest).unwrap(), TEST_HASH);
    }

    #[test]
    fn rejects_unsupported_digest_algorithm() {
        assert!(parse_github_digest(&format!("sha1:{TEST_HASH}")).is_err());
    }

    #[test]
    fn validates_release_tags() {
        assert!(validate_release_tag("v2026.23.0").is_ok());
        assert!(validate_release_tag("v2026.23.1").is_ok());
        assert!(validate_release_tag("v2026.23.0-rc1").is_ok());
        assert!(validate_release_tag("../unexpected").is_err());
        assert!(validate_release_tag("v").is_err());
    }

    #[test]
    fn validates_exact_asset_url() {
        assert!(
            validate_asset_url(
                "https://github.com/f1db/f1db/releases/download/v2026.23.0/f1db-sqlite.zip",
                "v2026.23.0",
                ARCHIVE_NAME
            )
            .is_ok()
        );

        assert!(
            validate_asset_url(
                "https://example.com/f1db-sqlite.zip",
                "v2026.23.0",
                ARCHIVE_NAME
            )
            .is_err()
        );
    }
}
