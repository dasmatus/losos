#!/usr/bin/env python3
"""package_versions.py on the tags the tracked projects really publish.

    python3 .github/scripts/test_package_versions.py
"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from package_versions import compare, newest, releases  # noqa: E402


class Releases(unittest.TestCase):
    def test_reads_each_projects_spelling(self):
        for prefix, tag, version in [
            ("v", "v262.2", "262.2"),
            ("curl-", "curl-8_24_0", "8.24.0"),
            ("openssl-", "openssl-3.5.10", "3.5.10"),
            ("V_", "V_10_6_P2", "10.6p2"),
            ("dbus-", "dbus-1.16.6", "1.16.6"),
            ("", "20261124", "20261124"),
        ]:
            self.assertEqual(releases([tag], prefix), [version])

    def test_leaves_out_what_is_not_a_release(self):
        for prefix, tag in [
            ("v", "v263-rc1"),
            ("v", "v2.43-devel"),
            ("v", "v2.42-start"),
            ("openssl-", "openssl-4.1.0-beta2"),
            ("curl-", "tiny-curl-8_4_0"),
            ("curl-", "rc-8_24_0-1"),
            ("dbus-", "dbus-object-names-branchpoint"),
            ("glibc-", "glibc-2.44.9000"),
        ]:
            self.assertEqual(releases([tag], prefix), [], tag)


class Newest(unittest.TestCase):
    def test_orders_by_number(self):
        self.assertEqual(newest(["7.3.9", "7.3.10", "7.2.30"]), "7.3.10")
        self.assertEqual(newest(["10.6p1", "10.6p2", "10.5p1"]), "10.6p2")
        self.assertIsNone(newest([]))

    def test_stays_in_the_line_nixpkgs_ships(self):
        versions = ["4.1.1", "3.6.5", "3.5.10", "3.5.9"]
        self.assertEqual(newest(versions, "3.5.9"), "3.5.10")
        self.assertEqual(newest(versions), "4.1.1")


class Compare(unittest.TestCase):
    def test_places_nixpkgs_against_upstream(self):
        self.assertEqual(compare("8.24.0", "8.24.0"), "up-to-date")
        self.assertEqual(compare("263", "263.0"), "up-to-date")
        self.assertEqual(compare("7.4", "7.3.10"), "ahead")
        self.assertEqual(compare("10.6p1", "10.6p2"), "behind")

    def test_a_shared_start_is_not_the_same_release(self):
        self.assertEqual(compare("7.3.1", "7.3.10"), "behind")
        self.assertEqual(compare("2.42", "2.42.4"), "behind")


if __name__ == "__main__":
    unittest.main()
