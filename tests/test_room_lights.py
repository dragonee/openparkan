"""Stream 20: a building's glowing interior faces, as lights on the units in its rooms."""

from __future__ import annotations

import struct

import pytest

from openparkan import mesh


def record(node, position, normal, colour, area):
    return struct.pack("<I11f", node, *position, *normal, *colour, 0.0, area)


def test_a_record_is_a_node_a_place_a_way_a_colour_and_an_area():
    blob = (record(7, (1.0, 2.0, 3.0), (0.0, 0.0, 1.0), (1.0, 0.0, 0.0), 119.5)
            + record(4, (0.0, 0.0, 6.5), (0.0, 0.0, -1.0), (0.0, 0.5, 0.0), 2.25))
    floor, ceiling = mesh.parse_room_lights(blob, 2)
    assert floor == mesh.RoomLight(7, (1.0, 2.0, 3.0), (0.0, 0.0, 1.0), (1.0, 0.0, 0.0), 119.5)
    assert (ceiling.node, ceiling.normal, ceiling.area) == (4, (0.0, 0.0, -1.0), 2.25)


def test_a_stream_of_another_length_is_refused():
    with pytest.raises(ValueError, match="2 records"):
        mesh.parse_room_lights(b"\0" * mesh.ROOM_LIGHT_SIZE, 2)
