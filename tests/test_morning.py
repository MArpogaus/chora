#!/usr/bin/python3
"""Selftest of the plain-file readers of plugins/chora-mc/collectors/morning.py, without a session.

Usage: python3 -I tests/test_morning.py [-v]
"""

import importlib.util
import json
import mailbox
import pathlib
import sys
import tempfile
import unittest
import unittest.mock

sys.dont_write_bytecode = True

ROOT = pathlib.Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("morning", ROOT / "plugins/chora-mc/collectors/morning.py")
morning = importlib.util.module_from_spec(spec)
spec.loader.exec_module(morning)

ORG = """#+TODO: TODO WAIT | DONE
* Standup  :team:
  <2026-12-04 Fri 09:30-10:00>
* TODO Record a chora screencast
  DEADLINE: <2026-12-04 Fri>
* TODO Call Anna
  SCHEDULED: <2026-12-04 Fri 16:00>
* DONE Pay the invoice
  SCHEDULED: <2026-12-04 Fri>
* TODO Tomorrow
  SCHEDULED: <2026-12-05 Sat>
* WAIT Repeating
  <2026-12-01 Tue 08:00 +1w>
"""


class Empty(unittest.TestCase):
    """The page of a machine without any of the sources speaks to a person."""

    def page(self, **more):
        with tempfile.TemporaryDirectory() as home:
            env = {"HOME": home, "PATH": home, **more}
            with unittest.mock.patch.dict(morning.os.environ, env, clear=True):
                title, text = morning.lead(None)
                mail_title, mail = morning.mail()
                return [title, mail_title], text + morning.day_lines(None) + mail + morning.reading()

    def test_no_line_names_a_program_or_a_variable(self):
        words = " ".join(self.page()[1])
        for word in ("notmuch", "MC_", "org file", "mc reads", "digest"):
            self.assertNotIn(word, words)

    def test_a_german_page_has_no_english_line(self):
        english, german = self.page(LANG="en_US.UTF-8"), self.page(LANG="de_DE.UTF-8")
        self.assertEqual(set(english[1]) & set(german[1]), set())
        self.assertNotEqual(english[0][0], german[0][0])
        with unittest.mock.patch.dict(morning.os.environ, {"LC_ALL": "de_DE.UTF-8", "CHORA_NOW": "1796367600"}):
            title, text = morning.lead(["09:00\tStandup", "16:00\tCall", "\tPay", "\tWrite"])
            shown = " ".join([*text, *morning.day_lines(["\tPay"]), morning.mail_title(2), morning.more(3)])
        self.assertEqual(title, "Pay")
        for word in ("today", "next at", "due", "new", "more"):
            self.assertNotIn(word, shown)

    def test_the_lead_has_another_title_than_the_day(self):
        self.assertNotIn("The day", self.page()[0])

    def test_the_file_of_the_reading_list_is_named_from_the_home(self):
        self.assertIn("~/Notes/reading.md", " ".join(self.page()[1]))


class Org(unittest.TestCase):
    def test_the_entries_of_today_without_the_done_and_the_other_days(self):
        got = morning.org_entries(ORG, "2026-12-04")
        self.assertEqual(sorted(got), [("", "Record a chora screencast"), ("09:30-10:00", "Standup"), ("16:00", "Call Anna")])

    def test_the_lines_have_the_form_of_agenda_sh(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = pathlib.Path(tmp) / "a.org"
            path.write_text(ORG.replace("2026-12-05", "2099-01-01").replace("2026-12-04", morning.time.strftime("%Y-%m-%d")))
            self.assertEqual(morning.org_day([path]), ["09:30-10:00\tStandup", "16:00\tCall Anna", "\tRecord a chora screencast"])

    def test_the_page_has_the_time_that_the_clocks_of_the_looks_show(self):
        """`CHORA_NOW` pins the clocks of the looks; the page of the same morning read the clock of the machine: "none left"."""
        with tempfile.TemporaryDirectory() as tmp, unittest.mock.patch.dict(morning.os.environ, CHORA_NOW="1796370120"):
            path = pathlib.Path(tmp) / "a.org"
            path.write_text(ORG)
            lines = morning.org_day([path])
        with unittest.mock.patch.dict(morning.os.environ, CHORA_NOW="1796370120"):
            self.assertEqual(morning.lead(lines), ("Record a chora screencast", ["2 entries today, the next at 09:30: Standup."]))

    def test_the_agenda_page_gets_the_entries_and_its_footer_the_next_one(self):
        """Without Emacs agenda.sh fills nothing: the Agenda page said "Nothing planned today" beside a full morning."""
        lines = ["09:30-10:00\tStandup", "15:00\tReview", "\tTax"]
        noon = morning.time.struct_time((2026, 12, 24, 12, 0, 0, 3, 358, 0))
        with unittest.mock.patch.object(morning, "now", return_value=noon):
            calls = morning.agenda(lines)
        self.assertEqual(calls[0], ("panel.set", {"scene": "agenda", "panel": "today", "lines": lines}))
        self.assertEqual(calls[1], ("content.set", {"content": "next", "lines": ["15:00  Review"]}))

    def test_the_agenda_page_without_a_file_says_what_the_morning_says(self):
        """"Nothing planned today" would be no truth: nobody looked."""
        [page, footer] = morning.agenda(None)
        self.assertEqual(page[1]["lines"], morning.day_lines(None))
        self.assertEqual(footer[1]["lines"], [])
        self.assertEqual(morning.agenda([])[0][1]["lines"], [], "a file with nothing today")

    def test_a_file_that_is_not_utf_8_keeps_its_day(self):
        """One umlaut in Latin-1 ended the collector, and the pages stayed empty."""
        with tempfile.TemporaryDirectory() as tmp, unittest.mock.patch.dict(morning.os.environ, CHORA_NOW="1796370120"):
            path = pathlib.Path(tmp) / "a.org"
            path.write_bytes("* Grüße\n  <2026-12-04 Fri 09:30>\n".encode("latin-1"))
            self.assertEqual(morning.org_day([path]), ["09:30\tGr\ufffd\ufffde"])

    def test_a_reading_list_that_is_not_utf_8_shows(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = pathlib.Path(tmp) / "reading.md"
            path.write_bytes("- Grüße\n".encode("latin-1"))
            with unittest.mock.patch.dict(morning.os.environ, MC_READING=str(path)):
                self.assertEqual(morning.reading(), ["Gr\ufffd\ufffde"])

    def test_a_file_that_is_not_there_is_no_agenda(self):
        self.assertIsNone(morning.org_day(["/nonexistent.org"]))

    def test_the_keywords_of_the_file_win_over_the_default(self):
        self.assertEqual(morning.org_keywords(ORG), (["TODO", "WAIT", "DONE"], ["DONE"]))
        self.assertEqual(morning.org_keywords("* x"), (["PROJ", "TODO", "NEXT", "WAIT", "DONE", "KILL"], ["DONE", "KILL"]))


class Mail(unittest.TestCase):
    def write(self, box, subject, who, date, flags=""):
        msg = mailbox.MaildirMessage(f"From: {who}\nSubject: {subject}\nDate: {date}\n\nbody\n")
        msg.set_flags(flags)
        box.add(msg)

    def test_a_maildir_shows_the_unread_newest_first(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = pathlib.Path(tmp) / "Maildir"
            box = mailbox.Maildir(path)
            self.write(box, "old", "A <a@x.org>", "Fri, 04 Dec 2026 07:00:00 +0100")
            self.write(box, "read", "B <b@x.org>", "Fri, 04 Dec 2026 09:00:00 +0100", "S")
            self.write(box, "new", "C <c@x.org>", "Fri, 04 Dec 2026 08:00:00 +0100")
            self.assertEqual(morning.mail_of_files(path), ("Mail, 2 new", ["C: new", "A: old"]))

    def test_a_header_in_a_wrong_or_unknown_charset_shows(self):
        """One such mail, common in spam, ended the collector before it sent the agenda."""
        with tempfile.TemporaryDirectory() as tmp:
            path = pathlib.Path(tmp) / "Maildir"
            box = mailbox.Maildir(path)
            for subject in (b"=?utf-8?Q?Gr=FC=DFe?=", b"=?foo-8?Q?x?="):
                box.add(b"From: A <a@x.org>\nSubject: " + subject + b"\n\nbody\n")
            title, lines = morning.mail_of_files(path)
        self.assertEqual(title, "Mail, 2 new")
        self.assertEqual(sorted(lines), ["A: =?foo-8?Q?x?=", "A: Gr\ufffd\ufffde"])

    def test_an_mbox_file_shows_what_has_no_read_flag(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = pathlib.Path(tmp) / "inbox"
            box = mailbox.mbox(path)
            box.add(mailbox.mboxMessage("From: A <a@x.org>\nSubject: one\n\nbody\n"))
            read = mailbox.mboxMessage("From: B <b@x.org>\nSubject: two\n\nbody\n")
            read.set_flags("RO")
            box.add(read)
            box.close()
            self.assertEqual(morning.mail_of_files(path), ("Mail, 1 new", ["A: one"]))

    def test_a_path_that_is_no_mailbox_says_so(self):
        title, lines = morning.mail_of_files("/nonexistent/Maildir")
        self.assertEqual(title, "Mail")
        self.assertIn("/nonexistent/Maildir", lines[0])


class Main(unittest.TestCase):
    def test_the_agenda_goes_out_before_the_other_sources_are_read(self):
        """A source that fails takes the appointments of nobody."""
        sent = []
        with (
            unittest.mock.patch.object(morning.sys, "argv", ["morning.py", "--agenda"]),
            unittest.mock.patch.object(morning, "day", return_value=["09:30\tStandup"]),
            unittest.mock.patch.object(morning, "weather", side_effect=ValueError),
            unittest.mock.patch.object(morning, "run", lambda *args, **_: sent.append(json.loads(args[-1])) or ""),
            self.assertRaises(ValueError),
        ):
            morning.main()
        self.assertEqual(sent[0]["panel"], "today")
        self.assertEqual(sent[0]["lines"], ["09:30\tStandup"])

    def test_a_long_day_shows_as_far_as_the_page_holds_it(self):
        """mc refuses a panel with more than 4 KiB: the page said that there are no appointments at all."""
        for day in ([f"\tTask {n} für heute" for n in range(300)], ["23:59\t" + "Wörter " * 20000]):
            sent = []
            with unittest.mock.patch.object(morning, "run", lambda *args, sent=sent, **_: sent.append(json.loads(args[-1])) or ""):
                title, text = morning.lead(day)
                lead = {"scene": "morning", "panel": "lead", "title": title, "lines": text}
                morning.send([*morning.agenda(day), ("panel.set", lead)], show=False)
            for call in sent:
                self.assertLessEqual(len("\n".join(call["lines"]).encode()), 4096)
                self.assertLessEqual(len(call.get("title", "").encode()), 4096)
            shown = sent[0]["lines"]
            self.assertEqual(shown[0][:5], day[0][:5])
            if len(day) > 1:
                self.assertEqual(shown[-1], morning.more(300 - (len(shown) - 1)))


if __name__ == "__main__":
    unittest.main()
