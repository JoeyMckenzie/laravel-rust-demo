use laravel::config::Section;
use laravel::container::singleton;
use laravel::http::client;
use laravel::time::ToSpan;

use crate::config::Linkboard;

/// Reads the `<title>` of a web page. The container builds one and shares it.
pub struct PageTitles {
    user_agent: String,
}

#[singleton]
async fn page_titles(config: Section<Linkboard>) -> laravel::Result<PageTitles> {
    Ok(PageTitles {
        user_agent: config.user_agent.clone(),
    })
}

impl PageTitles {
    pub async fn fetch(&self, url: &str) -> laravel::Result<Option<String>> {
        let response = client::get(url)
            .user_agent(&self.user_agent)
            .timeout(10.seconds())
            .ensure_successful()
            .await?;

        Ok(extract_title(&response.text()))
    }
}

fn extract_title(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let open = lower.find("<title")?;
    let start = open + lower[open..].find('>')? + 1;
    let end = start + lower[start..].find("</title>")?;
    let title = html[start..end].split_whitespace().collect::<Vec<_>>().join(" ");

    (!title.is_empty()).then_some(title)
}

#[cfg(test)]
mod tests {
    use super::extract_title;

    #[laravel::test]
    fn finds_a_title_and_collapses_its_whitespace() {
        let html = "<html><head><TITLE lang=\"en\">\n  Rust\n  Language </TITLE></head></html>";

        assert_eq!(extract_title(html).as_deref(), Some("Rust Language"));
        assert_eq!(extract_title("<p>No title</p>"), None);
    }
}
