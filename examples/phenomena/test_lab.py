"""Run with py examples/phenomena/test_lab.py."""

import unittest
import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
from render import surface


class Reconstruction(unittest.TestCase):
    def check_mesh(self, coordinates, components):
        p = np.asarray(coordinates) * 0.125
        saved = p.copy()
        target = np.full(len(p), 0.125**3)
        vertices, triangles, _, volume = surface(p, target, 0.025, 0.065)
        np.testing.assert_array_equal(p, saved)
        self.assertLess(abs(volume / target.sum() - 1), 0.01)
        edges = np.concatenate([triangles[:, [i, (i + 1) % 3]] for i in range(3)])
        _, counts = np.unique(np.sort(edges, axis=1), axis=0, return_counts=True)
        self.assertTrue(np.all(counts == 2))
        graph = coo_matrix((np.ones(len(edges)), edges.T), shape=(len(vertices),) * 2)
        self.assertEqual(
            connected_components(graph, directed=False, return_labels=False), components
        )

    def test_separate_droplets(self):
        self.check_mesh([(-3, 1, 2), (1, 1, 2)], 2)

    def test_sheet(self):
        self.check_mesh(list(np.ndindex(6, 5, 1)), 1)

    def test_closed_cavity(self):
        self.check_mesh([v for v in np.ndindex(9, 9, 9) if min(v) < 2 or max(v) > 6], 2)

    def test_overhang(self):
        self.check_mesh(
            [(x, y, z) for x, y, z in np.ndindex(7, 3, 6) if x < 2 or z > 3], 1
        )


if __name__ == "__main__":
    unittest.main()
