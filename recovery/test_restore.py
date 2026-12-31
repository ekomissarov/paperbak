"""Run with python -m unittest discover -s recovery. No scanner or network needed."""
import unittest
import zlib
from unittest.mock import patch

import numpy as np

import paperbak_restore as reader


class SamplingTests(unittest.TestCase):
    def test_threshold_plateaus(self):
        for values, expected in [
            ([0, 255], 128),
            ([0, 0, 0], 128),
            ([0, 0, 60, 255, 255], 158),
            ([0, 0, 127, 128, 255, 255], 64),
        ]:
            self.assertEqual(reader.valley(np.asarray(values, np.uint8)), expected)

    def test_missing_marker_strip(self):
        # A constant image has zero phase. The middle strip borrows the left
        # anchor on a tie, even when the right strip has a different offset.
        grid = reader.Layout(5)
        image = np.zeros((101, 101), np.uint8)
        axis = np.array([3, 10, 17])
        shifts = np.array([[5., 5., 5.], [np.nan]*3, [-5., -5., -5.]])
        paths = grid.track(image, axis, axis, shifts)
        np.testing.assert_allclose(paths[:, 10], 5)
        np.testing.assert_allclose(paths[:, 17], -5)

    def test_simple_tick_and_diagnostic_xor(self):
        class Scan:
            def sample(self, x, y):
                # Two ticks shifted down three pixels on the first row.
                first = 35.5 * 600 / 25.4
                return np.where(np.abs(y - first - 3) < .1, 0., 255.)

            def bits(self, x, y, cell):
                self.last_y = y
                bits = np.zeros(x.shape, dtype=bool)
                bits[0, -1] = True  # damaged XOR column only
                return bits

        scan = Scan()
        with patch('sys.stderr') as log:
            data, count, suspect = reader.read_simple(scan, {"module": 7, "C": 2016})
        self.assertTrue(log.write.called)
        self.assertEqual(data, bytes(2016))
        self.assertEqual(count, 0)
        self.assertFalse(suspect.any())
        # Missing ticks retain the last known shift through the parity table.
        np.testing.assert_allclose(scan.last_y[0], (35.5 + 1.5*126 + 4)*600/25.4 + 3)

    def test_header_shift_and_conflict(self):
        # Isolate search and CRC handling from the RS codec.
        def strip(identifier):
            body = b'PBAK' + bytes([1, 1, 0, 3, 32, identifier]) + bytes(188)
            return np.unpackbits(np.frombuffer(body + zlib.crc32(body).to_bytes(4, 'big')
                                               + bytes(32), np.uint8)).reshape(234, 8).T

        class Scan:
            bottom = None

            def bits(self, x, y, cell):
                if y[0, 0] == 261 and x[0, 0] == 1104:
                    return strip(1)
                if self.bottom is not None and y[0, 0] == 6576:
                    return strip(self.bottom)
                return np.zeros_like(x, dtype=np.uint8)

        page = Scan()
        with patch.object(reader, 'rs_decode', return_value=0), \
             patch.object(reader, 'parse_header', side_effect=lambda raw: raw):
            self.assertEqual(reader.read_header(page)[9], 1)
            page.bottom = 1
            self.assertEqual(reader.read_header(page)[9], 1)
            page.bottom = 2
            with self.assertRaisesRegex(reader.Bad, 'disagree'):
                reader.read_header(page)


if __name__ == '__main__':
    unittest.main()
