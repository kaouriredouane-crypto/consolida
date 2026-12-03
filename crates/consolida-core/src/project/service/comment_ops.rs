//! Comments on cells and key messages (PRD EX-A04, EX-A05). Stored in the
//! catalog (kind `COMMENT`, key = zero-padded id): no schema change. Each
//! write is journalled. Comments stay open on a locked version: they
//! annotate the figures, they do not change them.

use super::settings_ops::err_internal;
use super::{err, store, ProjectService, ServiceResult, Target};
use crate::project::time::iso8601;
use crate::project::workflow::{clean_body, Comment, NewComment};
use crate::security::permissions::{access, Access, Permission, Scope};

const KIND: &str = "COMMENT";

fn visible(scope: &Scope, c: &Comment) -> bool {
    scope.covers_entity(&c.entity) || c.bu.as_ref().is_some_and(|b| scope.bus.contains(b))
}

impl ProjectService {
    pub(super) fn load_comments(&self) -> ServiceResult<Vec<Comment>> {
        Ok(self
            .repo
            .catalog(KIND)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<Comment>(j).ok())
            .collect())
    }

    fn put_comment(&mut self, c: &Comment) -> ServiceResult<()> {
        let json = serde_json::to_string(c).map_err(|e| err_internal(&e))?;
        self.repo
            .put_catalog(KIND, &format!("{:010}", c.id), c.id, &json)
            .map_err(store)
    }

    /// Comments of a version (all versions when `None`) the user may see.
    pub fn list_comments(&mut self, version: Option<String>, now_ms: i64) -> ServiceResult<Vec<Comment>> {
        let scope = self.view_scope(now_ms)?;
        Ok(self
            .load_comments()?
            .into_iter()
            .filter(|c| version.as_ref().is_none_or(|v| &c.version == v))
            .filter(|c| visible(&scope, c))
            .collect())
    }

    /// Adds a comment, or a reply to a thread (the direction replies only).
    pub fn add_comment(&mut self, n: NewComment, now_ms: i64) -> ServiceResult<Comment> {
        let target = match &n.bu {
            Some(bu) => Target::Bu {
                entity: &n.entity,
                bu,
            },
            None => Target::Entity(&n.entity),
        };
        let user = self.require(now_ms, Permission::Comment, target)?;
        let reply_only = access(user.role, Permission::Comment) == Access::ReadAndReply;
        let scope = self.view_scope(now_ms)?;
        let body = clean_body(&n.body).map_err(|k| err("INVALID_INPUT", k))?;
        let settings = self.load_settings()?;
        if !settings.versions.iter().any(|v| v.code == n.version)
            || !settings.accounts.iter().any(|a| a.code == n.account)
        {
            return Err(err("NOT_FOUND", "errors.notFound"));
        }
        let comments = self.load_comments()?;
        let (entity, bu, account, period, version) = match n.parent {
            Some(id) => {
                let root = comments
                    .iter()
                    .find(|c| c.id == id && c.parent.is_none())
                    .filter(|c| visible(&scope, c))
                    .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
                // A reply belongs to the thread of its root.
                (
                    root.entity.clone(),
                    root.bu.clone(),
                    root.account.clone(),
                    root.period.clone(),
                    root.version.clone(),
                )
            }
            None if reply_only => return Err(err("FORBIDDEN", "comments.errors.replyOnly")),
            None => (n.entity, n.bu, n.account, n.period, n.version),
        };
        let comment = Comment {
            id: comments.iter().map(|c| c.id).max().unwrap_or(0) + 1,
            version,
            entity,
            bu,
            account,
            period,
            parent: n.parent,
            author: user.login.clone(),
            author_name: user.display_name.clone(),
            created_at: iso8601(now_ms),
            body,
            key_message: n.key_message && n.parent.is_none(),
            status: "OPEN".into(),
        };
        self.put_comment(&comment)?;
        self.audit(
            now_ms,
            "COMMENT_ADD",
            "comment",
            &comment.id.to_string(),
            None::<&()>,
            Some(&comment),
        )?;
        Ok(comment)
    }

    /// Thread root the user may manage (not the direction, not a reply).
    fn managed_root(&mut self, id: i64, now_ms: i64) -> ServiceResult<Comment> {
        let c = self
            .load_comments()?
            .into_iter()
            .find(|c| c.id == id && c.parent.is_none())
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        let target = match &c.bu {
            Some(bu) => Target::Bu {
                entity: &c.entity,
                bu,
            },
            None => Target::Entity(&c.entity),
        };
        let user = self.require(now_ms, Permission::Comment, target)?;
        if access(user.role, Permission::Comment) == Access::ReadAndReply {
            return Err(super::forbidden());
        }
        Ok(c)
    }

    /// Marks a thread resolved or open again.
    pub fn set_comment_resolved(&mut self, id: i64, resolved: bool, now_ms: i64) -> ServiceResult<Comment> {
        let before = self.managed_root(id, now_ms)?;
        let after = Comment {
            status: if resolved { "RESOLVED" } else { "OPEN" }.into(),
            ..before.clone()
        };
        self.put_comment(&after)?;
        self.audit(
            now_ms,
            "COMMENT_STATUS",
            "comment",
            &id.to_string(),
            Some(&before),
            Some(&after),
        )?;
        Ok(after)
    }

    /// Flags a thread as a key message for the management summary.
    pub fn set_key_message(&mut self, id: i64, key_message: bool, now_ms: i64) -> ServiceResult<Comment> {
        let before = self.managed_root(id, now_ms)?;
        let after = Comment {
            key_message,
            ..before.clone()
        };
        self.put_comment(&after)?;
        self.audit(
            now_ms,
            "COMMENT_KEY_MESSAGE",
            "comment",
            &id.to_string(),
            Some(&before),
            Some(&after),
        )?;
        Ok(after)
    }
}
