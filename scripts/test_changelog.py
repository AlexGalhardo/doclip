"""Run with: python -m unittest discover -s scripts"""

import unittest

from changelog import COMMIT_URL, Commit, format_errors, notes, render

SHA = "a1b2c3d" + "0" * 33


def commit(subject: str, body: str = "") -> Commit:
    return Commit(SHA, subject, body)


class RenderTest(unittest.TestCase):
    def test_line_matches_the_release_format(self) -> None:
        self.assertEqual(
            render([commit("feat(web): offer a <b> tag")]),
            f"### Added\n\n- **web:** Offer a \\<b> tag ([a1b2c3d]({COMMIT_URL}{SHA}))",
        )

    def test_sections_follow_type_scope_and_footers(self) -> None:
        rendered = render(
            [
                commit("fix(ui): one"),
                commit("feat(security): two"),
                commit("feat!: three"),
                commit("revert: four"),
                commit("feat(ui): five"),
                commit("docs: skipped"),
                commit("chore(release): v1.0.0"),
                commit("refactor(ui): six", "Removed: the old tabs"),
            ]
        )
        headings = [line for line in rendered.splitlines() if line.startswith("### ")]
        self.assertEqual(
            headings,
            ["### Added", "### Changed", "### Removed", "### Fixed", "### Security"],
        )
        self.assertNotIn("Skipped", rendered)
        self.assertEqual(format_errors(rendered), [])


class CheckTest(unittest.TestCase):
    def test_notes_stop_before_the_next_version_and_the_links(self) -> None:
        text = "## [0.2.0] - x\n\nsecond\n\n## [0.1.0] - y\n\nfirst\n\n[0.1.0]: https://a\n"
        self.assertEqual(notes(text, "0.2.0"), "second")
        self.assertEqual(notes(text, "0.1.0"), "first")
        self.assertIsNone(notes(text, "0.3.0"))

    def test_rejects_prose_unknown_sections_and_wrong_order(self) -> None:
        good = render([commit("fix: one")])
        self.assertEqual(format_errors(good), [])
        self.assertTrue(format_errors(good + "\n\nSome prose."))
        self.assertTrue(format_errors(good + "\n\n### Notes"))
        self.assertTrue(format_errors(good + "\n\n" + render([commit("feat: two")])))
        self.assertTrue(format_errors("### Added"))


if __name__ == "__main__":
    unittest.main()
