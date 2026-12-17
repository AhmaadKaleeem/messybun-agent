//! The claude.ai connectors people use most, read from claude.ai/directory. Claude Code has
//! no command that lists them. A row opens that connector's page on claude.ai.
use serde_json::{Value, json};

/// (page id, name, one short line)
const POPULAR: &[(&str, &str, &str)] = &[
    (
        "01PoHZZkGN1CnSkTGNn7178Z",
        "Google Drive",
        "Search, read, and upload files",
    ),
    (
        "015pNiaBf85q2h1bpA8p89sM",
        "Gmail",
        "Draft replies and search your inbox",
    ),
    (
        "016FVKQj5W26B3Bim6yo2tQU",
        "Google Calendar",
        "Manage your schedule",
    ),
    (
        "014xGHFzSzMLsgS2uFmEjqT3",
        "Google Sheets",
        "Read and update spreadsheets",
    ),
    (
        "01SSk5vJNdLwa39KRMhbnvuX",
        "Microsoft 365",
        "Outlook mail, calendar and files",
    ),
    (
        "01W6Ba2xy7twBwh8k4sA2Q99",
        "Canva",
        "Create and export designs",
    ),
    (
        "01C3zRN2CDHCRakw7SbfissT",
        "Slack",
        "Send messages and read Slack",
    ),
    (
        "01E5qTAcHfq3r1UJ8Zxgzjae",
        "Notion",
        "Search and update your workspace",
    ),
    (
        "01F7zEuKbSuoefSykF28qRRZ",
        "Google Docs",
        "Edit and summarize documents",
    ),
    (
        "013BxjuGY9TncFjLU1yFofDa",
        "Atlassian",
        "Jira, Confluence and Bitbucket",
    ),
    (
        "01RcjvfHKwvWKLSQEDPbefN9",
        "Figma",
        "Design context for code",
    ),
    (
        "01F3Jw6eMm1Xg6RjYorJk9a1",
        "Google Slides",
        "Read and edit presentations",
    ),
    ("013CRFQ15YrJxkCEeVQkVAXH", "Supabase", ""),
    ("01GspQuSmei9YPvxHV3Bzrb1", "Shopify", ""),
    ("01ABME1U7695NQpBJB7KPLc7", "ElevenLabs", ""),
    ("01UDE2QdKnyQrqLrP23yDCQj", "vidIQ", ""),
    ("01HiWZZ9xH5fGjqfcsZLxJnN", "HubSpot", ""),
    ("01GeTtLZyL5q42XzLiAXdFEz", "Vercel", ""),
    ("01XunKF5gozzaoP55m3XKgUm", "Linear", "Issues and projects"),
    ("01AZBYpTGwaSxBxU6RVBE6r9", "Granola", ""),
    ("01H2dGf1p3QuN2RHcv5WethE", "PubMed", ""),
    ("01JHBX2czEYj3jkgEzbE1ECH", "Firecrawl", ""),
    ("0197S1tHeV8YVJZdNtMxMEYn", "Asana", ""),
    ("014jiwjzCNjK1wPMAj9zibmc", "Dropbox", ""),
    ("017oWX9xDRL2TsTP3jVw6bEJ", "Context7", ""),
    ("015GEv1jfPsNJ6Z8655TRGmU", "Adobe", ""),
    ("01N35VrSRWtokuLHCspAvwny", "ClickUp", ""),
    ("014osABxXqbaCH5iNLnwnkK1", "Zoom", ""),
    ("01A88LWQNQH8QphTpmRvemcH", "monday.com", ""),
    ("01F7VepzhsKvuhqRDbZ4L8ec", "Miro", ""),
    ("01S79jXsemdsJbBPwkiPi24G", "Airtable", ""),
    ("01DrwBf25MBGh2TJ39WG5fcb", "Datadog", ""),
    ("016bz2trS83AFYCekLeLKfmS", "Cloudflare", ""),
    ("01GHYXz9vQELFPWB43zjqx5h", "Trello", ""),
    ("01GyyLnJ117JnFssX4rAy6wG", "Netlify", ""),
    ("01Su6uEzNVoBN6TCicTbQvGv", "Todoist", ""),
    ("01URVxL35jsSNDHkMpF9tJSN", "Stripe", ""),
    ("014t8oBHeqRq5FopFvr2a6SU", "Zapier", ""),
];

/// Adds the popular connectors this account does not have yet, as "Not connected".
pub fn add_popular(items: &mut Vec<Value>) {
    for (id, name, about) in POPULAR {
        let have = items.iter().any(|item| {
            item["kind"] == "connector"
                && item["name"]
                    .as_str()
                    .is_some_and(|n| n.eq_ignore_ascii_case(name))
        });
        if !have {
            items.push(
                json!({"id": name, "name": name, "about": about, "state": "Not connected",
                "url": format!("https://claude.ai/plugins/id/plugin_{id}"), "kind": "connector"}),
            );
        }
    }
}
