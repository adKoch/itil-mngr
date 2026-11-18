#!/usr/bin/env python3
"""Tests of check_function_length.py and the modules it uses; the lint group runs them first."""

import unittest
from pathlib import Path

from check_function_length import LongFunction, is_listed
from rust_functions import functions_in


def rust_function(length: int, above: str = "") -> str:
    """A function of `length` lines, from its `fn` line to its closing brace."""
    body = ["    let x = 1;"] * (length - 2)
    return above + "\n".join(["fn sample() {", *body, "}"]) + "\n"


def only_function(source: str):
    functions = functions_in(source)
    assert len(functions) == 1, functions
    return functions[0]


class Limits(unittest.TestCase):
    def test_a_function_of_20_lines_passes_and_one_of_21_fails(self):
        self.assertFalse(only_function(rust_function(20)).is_too_long())
        self.assertTrue(only_function(rust_function(21)).is_too_long())

    def test_the_exception_comment_allows_up_to_30_lines(self):
        marked = "// One arm per kind reads better (clean-code exception).\n#[must_use]\n"
        self.assertFalse(only_function(rust_function(28, marked)).is_too_long())
        self.assertFalse(only_function(rust_function(30, marked)).is_too_long())
        self.assertTrue(only_function(rust_function(31, marked)).is_too_long())

    def test_a_mark_separated_from_the_function_by_code_does_not_count(self):
        source = "// clean-code exception\nconst A: u8 = 1;\n" + rust_function(21)
        self.assertTrue(only_function(source).is_too_long())

    def test_a_test_function_may_reach_30_lines(self):
        self.assertFalse(only_function(rust_function(30, "#[test]\n")).is_too_long())
        self.assertTrue(only_function(rust_function(31, "#[test]\n")).is_too_long())


class Counting(unittest.TestCase):
    def test_the_count_runs_from_the_fn_line_to_the_closing_brace_with_blank_lines(self):
        source = "/// Doc.\n#[inline]\npub fn a(\n    x: u8,\n) -> u8 {\n\n    // why\n    x\n}\n"
        function = only_function(source)
        self.assertEqual((function.name, function.line, function.length), ("a", 3, 7))

    def test_braces_in_strings_characters_and_comments_are_not_code(self):
        body = (
            '    let a = "}"; let b = \'}\'; let c = r#"}"#; // }\n    /* { /* } */ */ let d = 1;\n'
        )
        function = only_function("fn a<'x>(s: &'x str) -> &'x str {\n" + body + "    s\n}\n")
        self.assertEqual(function.length, 5)

    def test_a_declaration_without_body_and_a_function_pointer_are_not_counted(self):
        source = "trait T {\n    fn a(&self) -> u8;\n}\nstruct S {\n    f: fn(u8) -> u8,\n}\n"
        self.assertEqual(functions_in(source), [])

    def test_nested_functions_are_each_counted(self):
        source = "fn outer() {\n    fn inner() {\n    }\n}\n"
        self.assertEqual([f.length for f in functions_in(source)], [4, 2])


class Report(unittest.TestCase):
    def test_the_report_names_the_file_the_function_its_line_and_its_length(self):
        found = long_sample(21, above="\n")
        self.assertTrue(
            found.describe().startswith(
                "crates/a.rs:2: fn sample is 21 lines, over the limit of 20"
            )
        )

    def test_the_report_of_an_unmarked_function_names_the_exception_mark(self):
        self.assertIn("`clean-code exception`", long_sample(21).describe())


class Baseline(unittest.TestCase):
    def test_a_listed_function_passes_until_it_grows_past_its_listed_length(self):
        baseline = {"crates/a.rs sample": 25}
        self.assertTrue(is_listed(long_sample(25), baseline))
        self.assertFalse(is_listed(long_sample(26), baseline))

    def test_a_function_of_another_file_is_not_listed(self):
        self.assertFalse(is_listed(long_sample(25), {"crates/b.rs sample": 25}))


def long_sample(length: int, above: str = "") -> LongFunction:
    return LongFunction(Path("crates/a.rs"), only_function(rust_function(length, above)))


if __name__ == "__main__":
    unittest.main()
