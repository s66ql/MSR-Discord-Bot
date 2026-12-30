import unittest
from events import Lab

def event(ident="M1", **values):
    return {"guild_id": "TEST_GUILD", "channel_id": "TEST_FEEDBACK",
            "id": ident, **values}

class EventLabTests(unittest.TestCase):
    def setUp(self):
        self.lab = Lab(enabled=True)

    def submit(self, ident="M1", **other):
        p = event(ident, content="Synthetic left steering report", topic="left")
        p.update(other)
        return self.lab.dispatch("MESSAGE_CREATE", p, 0)

    def test_listener_off_by_default(self):
        self.assertEqual(Lab().dispatch("MESSAGE_CREATE", event(content="fixture"), 0), "ignored")

    def test_wrong_server_and_channel_and_dm(self):
        for extra in ({"guild_id": "OTHER"}, {"channel_id": "OTHER"}, {"guild_id": None}):
            self.assertEqual(self.submit(**extra), "ignored")
        self.assertEqual(self.lab.counts(), {})

    def test_bot_message_and_missing_content(self):
        self.assertEqual(self.submit(bot=True), "ignored")
        self.assertEqual(self.submit(content=""), "unavailable")
        self.assertEqual(self.lab.counts(), {})

    def test_duplicate_dispatch(self):
        self.assertEqual(self.submit(), "created")
        self.assertEqual(self.submit(), "duplicate")
        self.assertEqual(self.lab.counts(), {"left": 1})

    def test_partial_update_preserves_text(self):
        self.submit()
        self.assertEqual(self.lab.dispatch("MESSAGE_UPDATE", event(), 1), "partial")
        self.assertEqual(self.lab.counts(), {"left": 1})

    def test_edit_reopens_review(self):
        self.submit()
        self.lab.dispatch("MESSAGE_UPDATE", event(content="Synthetic right report"), 1)
        self.assertEqual(self.lab.counts(), {"unreviewed": 1})
        self.assertEqual(next(iter(self.lab.cases.values())).revision, 2)

    def test_edit_same_no_revision_increment(self):
        self.submit()
        self.assertEqual(self.lab.dispatch("MESSAGE_UPDATE", event(content="Synthetic left steering report"), 1), "unchanged")

    def test_delete_and_stale_create(self):
        self.submit()
        self.lab.dispatch("MESSAGE_DELETE", event(), 1)
        self.assertEqual(self.submit(), "ignored")
        self.assertEqual(self.lab.counts(), {})

    def test_bulk_delete_updates_counts(self):
        self.submit("M1")
        self.submit("M2")
        self.submit("M3", topic="right")
        self.lab.dispatch("MESSAGE_DELETE_BULK", event(ids=["M1", "M3"]), 1)
        self.assertEqual(self.lab.counts(), {"left": 1})

    def test_expire_edit_does_not_extend_ttl(self):
        self.submit()
        self.lab.dispatch("MESSAGE_UPDATE", event(content="Changed fictional text"), 13)
        self.lab.expire(14)
        self.assertEqual(self.lab.counts(), {})

    def test_wrong_channel_cannot_delete(self):
        self.submit()
        self.lab.dispatch("MESSAGE_DELETE", event(channel_id="OTHER"), 1)
        self.assertEqual(self.lab.counts(), {"left": 1})

if __name__ == "__main__":
    unittest.main()
