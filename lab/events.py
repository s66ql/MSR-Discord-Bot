"""Synthetic Discord-shaped events only. No network, tokens, or SDK."""
from dataclasses import dataclass

@dataclass
class Case:
    message_id: str
    channel_id: str
    topic: str
    text: str
    revision: int
    expires_at: int

class Lab:
    guild = "TEST_GUILD"
    channels = {"TEST_FEEDBACK", "TEST_REPORT_THREAD"}

    def __init__(self, enabled=False, ttl=14):
        self.enabled = enabled
        self.ttl = ttl
        self.cases = {}
        self.deleted = set()  # In-memory simulation only; no real identifiers.

    def dispatch(self, kind, payload, now):
        if (not self.enabled or payload.get("guild_id") != self.guild
                or payload.get("channel_id") not in self.channels):
            return "ignored"
        ch = payload["channel_id"]
        ids = payload.get("ids", []) if kind == "MESSAGE_DELETE_BULK" else [payload.get("id")]
        if kind in {"MESSAGE_DELETE", "MESSAGE_DELETE_BULK"}:
            for ident in ids:
                if ident is not None:
                    key = ch, ident
                    self.cases.pop(key, None)
                    self.deleted.add(key)
            return "removed"
        if kind not in {"MESSAGE_CREATE", "MESSAGE_UPDATE"} or not payload.get("id"):
            return "ignored"
        key = ch, payload["id"]
        if key in self.deleted or payload.get("bot"):
            return "ignored"
        if kind == "MESSAGE_CREATE":
            if key in self.cases:
                return "duplicate"
            if not payload.get("content"):
                return "unavailable"
            # Synthetic topic field stands for a reviewed classification.
            self.cases[key] = Case(payload["id"], ch, payload.get("topic", "unreviewed"),
                                   payload["content"], 1, now + self.ttl)
            return "created"
        if key not in self.cases:
            return "unknown"
        old = self.cases[key]
        if "content" not in payload:
            return "partial"
        if payload["content"] == old.text:
            return "unchanged"
        old.text = payload["content"]
        old.topic = "unreviewed"
        old.revision += 1
        return "updated"

    def expire(self, now):
        for key, record in list(self.cases.items()):
            if record.expires_at <= now:
                self.cases.pop(key)
                self.deleted.add(key)

    def counts(self):
        counts = {}
        for record in self.cases.values():
            counts[record.topic] = counts.get(record.topic, 0) + 1
        return counts
