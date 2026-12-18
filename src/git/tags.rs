//! Tags: list, create and delete. A hidden ref keeps a deleted tag's object.

use std::io::{self, ErrorKind};

use serde_json::{Value, json};

use super::undo::record;
use super::{Done, Repo, commit_id};

impl Repo {
    /// Name, commit, and the text of an annotated tag or `null`.
    pub async fn tags(&self) -> io::Result<Vec<Value>> {
        self.required().await?;
        let listed = self
            .text(&[
                "for-each-ref",
                "--format=%(refname)%1f%(objecttype)%1f%(objectname)%1f%(*objectname)%1f%(contents:subject)%1e",
                "refs/tags/",
            ])
            .await?;
        Ok(listed
            .split('\u{1e}')
            .filter_map(|line| {
                let mut part = line.trim_start().split('\u{1f}');
                let name = part.next()?.strip_prefix("refs/tags/")?;
                let annotated = part.next()? == "tag";
                let (object, target, subject) = (part.next()?, part.next()?, part.next()?);
                Some(json!({
                    "name": name,
                    "commit": if annotated { target } else { object },
                    "text": annotated.then_some(subject),
                }))
            })
            .collect())
    }

    /// A light tag, or an annotated tag when there is text.
    pub async fn create_tag(
        &self,
        name: &str,
        commit: &str,
        text: Option<&str>,
    ) -> io::Result<Done> {
        self.expect(&["ready"]).await?;
        self.tag_name(name).await?;
        commit_id(commit)?;
        let text = text.map(str::trim).filter(|text| !text.is_empty());
        if text.is_some_and(|text| text.len() > 5000) {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "Write a shorter note.",
            ));
        }
        let mut args = vec!["tag"];
        if let Some(text) = text {
            args.extend(["-a", "-m", text]);
        }
        args.extend(["--end-of-options", name, commit]);
        self.run(&args).await?;
        let object = self
            .resolve(&format!("refs/tags/{name}"))
            .await
            .ok_or_else(|| io::Error::other("Git did not make the tag."))?;
        Ok(Done::new(
            json!({ "name": name }),
            record(
                format!("Created tag {name}"),
                json!({ "kind": "tag_create", "name": name, "commit": commit, "text": text }),
                json!({ "kind": "delete_tag", "name": name, "object": object }),
            ),
        ))
    }

    pub async fn delete_tag(&self, name: &str) -> io::Result<Done> {
        self.expect(&["ready"]).await?;
        self.tag_name(name).await?;
        let object = self
            .resolve(&format!("refs/tags/{name}"))
            .await
            .ok_or_else(|| io::Error::other(format!("There is no tag named {name}.")))?;
        let saved = self.hide(&object).await?;
        if let Err(error) = self.run(&["tag", "-d", "--end-of-options", name]).await {
            self.unhide(&saved).await;
            return Err(error);
        }
        Ok(Done::new(
            json!({ "saved": saved }),
            record(
                format!("Deleted tag {name}"),
                json!({ "kind": "tag_delete", "name": name }),
                json!({ "kind": "restore_tag", "name": name, "object": object }),
            ),
        ))
    }
}
