#!/usr/bin/env python3
"""Focused safety tests for the privacy-preserving terminal input relay."""

import unittest

from pane_navigation_diagnostic import RawCapture


class RawCaptureTests(unittest.TestCase):
    def setUp(self):
        class CaptureSocket:
            def __init__(self):
                self.packets = []

            def send(self, packet):
                self.packets.append(packet)

        self.raw_socket = CaptureSocket()
        self.capture = RawCapture(self.raw_socket)

    def test_captures_only_allowlisted_insert_encodings(self):
        encodings = (
            b"\x1b[2~",
            b"\x1b[2;2~",
            b"\x1b[2;6~",
            b"\x1b[57349;2u",
            b"\x1b[57349;6:1u",
        )
        for sequence in encodings:
            with self.subTest(sequence=sequence):
                self.capture.feed(sequence)
                packet = self.raw_socket.packets[-1]
                self.assertEqual(packet[:1], b"K")
                self.assertEqual(packet[9:], sequence)
        self.assertEqual(len(self.raw_socket.packets), len(encodings))

    def test_does_not_capture_text_or_bracketed_paste_contents(self):
        self.capture.feed(b"Private manuscript passage")
        self.capture.feed(b"\x1b[200~pasted manuscript passage\x1b[201~")
        self.assertEqual(self.raw_socket.packets, [])

    def test_retains_pane_prefix_capture(self):
        self.capture.feed(b"\x1c")
        packet = self.raw_socket.packets[-1]
        self.assertEqual(packet[:1], b"K")
        self.assertEqual(packet[9:], b"\x1c")


if __name__ == "__main__":
    unittest.main()
