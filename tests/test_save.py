"""Save games, on bytes this file builds itself."""

from __future__ import annotations

import struct

import pytest

from openparkan import save


def build_save(mission="missions/campaign/campaign.01/mission.01/",
               magic=save.MAGIC, version=save.VERSION, level=save.EASY,
               body=b"", length=None) -> bytes:
    raw = mission.encode("latin-1")
    out = bytearray(magic)
    out += bytes([version, level])
    out += struct.pack("<I", len(raw) if length is None else length)
    out += raw
    return bytes(out + body)


def record(archive: str, member: str, width: int = save.MEMBER_AT[0]) -> bytes:
    """The engine's two-string record: an archive field, then a member one.

    ``width`` is how much the archive name gets -- the engine writes both 32
    and 128, and a reader that knows only one silently drops the other.
    """
    return (archive.encode() + b"\0").ljust(width, b"\0") + \
           (member.encode() + b"\0").ljust(32, b"\0")


def test_a_save_reads_its_header():
    s = save.parse(build_save())
    assert s.version == save.VERSION
    assert s.level == save.EASY
    assert s.level_name == "EASY"
    assert s.mission == "missions/campaign/campaign.01/mission.01/"
    assert s.references == ()


def test_the_second_byte_is_the_difficulty():
    s = save.parse(build_save(mission="missions/single.02/", level=save.MEDIUM))
    assert s.level == save.MEDIUM
    assert s.level_name == "MEDIUM"
    assert save.parse(build_save(level=save.HARD)).level_name == "HARD"


def in_world(raw: bytes) -> bytes:
    """Bytes a scan should find, carried in a world the parse accepts."""
    world = bytes(save.WORLD_HEADER) + world_record(0x11000000, "", "land", [raw])
    return struct.pack("<I", len(world)) + world


def test_references_are_recovered_from_the_two_string_record():
    body = in_world(record("objects.rlb", "i_arm_b_05") + record("effects.rlb", "fx_smoke"))
    s = save.parse(build_save(body=body))
    assert [(r.archive, r.member) for r in s.references] == [
        ("objects.rlb", "i_arm_b_05"), ("effects.rlb", "fx_smoke"),
    ]
    assert s.members == (("objects.rlb", "i_arm_b_05"), ("effects.rlb", "fx_smoke"))


def test_repeated_members_are_listed_once():
    body = in_world(record("objects.rlb", "i_eng_b_03") * 3)
    s = save.parse(build_save(body=body))
    assert len(s.references) == 3
    assert s.members == (("objects.rlb", "i_eng_b_03"),)


def test_the_map_and_trees_are_found():
    body = in_world(b"\0DATA\\MAPS\\KM_14\\land\0" + b"MISSIONS\\SCRIPTS\\data.trf\0"
                    + b"MISSIONS\\SCRIPTS\\data.trf\0" + b"MISSIONS\\SCRIPTS\\c3m2p.trf\0")
    s = save.parse(build_save(body=body))
    assert s.map == "KM_14"
    assert s.trees == ("data.trf", "c3m2p.trf")


def test_a_save_with_neither_map_nor_tree_is_still_read():
    s = save.parse(build_save())
    assert s.map == ""
    assert s.trees == ()


def test_a_bad_magic_is_refused():
    with pytest.raises(save.SaveFormatError, match="not a save"):
        save.parse(build_save(magic=b"SAVE"))


def test_a_bad_version_is_refused():
    with pytest.raises(save.SaveFormatError, match="version 2"):
        save.parse(build_save(version=2))


def test_a_path_running_past_the_file_is_refused():
    with pytest.raises(save.SaveFormatError, match="mission path length"):
        save.parse(build_save(length=9999))


def test_a_truncated_header_is_refused():
    with pytest.raises(save.SaveFormatError, match="too short"):
        save.parse(save.MAGIC + b"\x01\x00")


SLOTS = """\
#############################################
# 14/6/2026 21:38
#############################################

OBJECT saveslots
\tquantity\t\t=\t7
END

OBJECT slot1
\tname\t\t=\t"my game"
\tfilename\t\t=\t"slot1.sav"
\tempty\t\t=\tFALSE
END

OBJECT slot7
\tname\t\t=\t"empty"
\tfilename\t\t=\t"slot7.sav"
\tempty\t\t=\tTRUE
END
"""


def test_the_slot_index_reads(tmp_path):
    d = tmp_path / save.DIRECTORY
    d.mkdir()
    (d / save.SLOTS).write_text(SLOTS.replace("\n", "\r\n"), "latin-1")
    got = save.slots(tmp_path)
    # the 'saveslots' object declares a quantity and has no filename, so it is
    # not a slot and must not be counted as one
    assert [s.slot for s in got] == ["slot1", "slot7"]
    assert got[0].name == "my game"
    assert got[0].filename == "slot1.sav"
    assert not got[0].empty
    assert got[1].empty


def test_the_quick_save_has_the_slot_after_the_save_pages_six(tmp_path):
    d = tmp_path / save.DIRECTORY
    d.mkdir()
    text = "OBJECT saveslots\n\tquantity\t\t=\t7\nEND\n" + "".join(
        f'OBJECT slot{i}\n\tname\t\t=\t"{"Quick Save" if i == 7 else "empty"}"\n'
        f'\tfilename\t\t=\t"slot{i}.sav"\n\tempty\t\t=\t{"FALSE" if i == 7 else "TRUE"}\nEND\n'
        for i in range(1, 8))
    (d / save.SLOTS).write_text(text.replace("\n", "\r\n"), "latin-1")
    got = save.slots(tmp_path)
    assert len(got) == save.MENU_SLOTS + 1
    quick = got[save.QUICK_SLOT]
    assert (quick.slot, quick.name, quick.filename, quick.empty) == (
        "slot7", "Quick Save", "slot7.sav", False)
    assert all(s.empty for s in got[:save.MENU_SLOTS])


def test_the_wide_record_is_found_too():
    body = in_world(record("objects.rlb", "fr_l_gener", width=save.MEMBER_AT[1]))
    s = save.parse(build_save(body=body))
    assert [(r.member, r.field) for r in s.references] == [("fr_l_gener", 128)]


def test_a_member_name_is_never_read_out_of_another_archive_name():
    """Landing 128 bytes on can fall inside a neighbouring archive name."""
    body = in_world(record("objects.rlb", "i_arm_b_05")
                    + record("objects.rlb", "i_arm_b_06")
                    + record("objects.rlb", "i_arm_b_07"))
    s = save.parse(build_save(body=body))
    assert all(r.member != "rlb" for r in s.references)
    assert {r.member for r in s.references} == {
        "i_arm_b_05", "i_arm_b_06", "i_arm_b_07"}


def name(text: str, width: int) -> bytes:
    return (text.encode() + b"\0").ljust(width, b"\0")


def world_record(ident: int, archive: str, member: str, chunks: list[bytes],
                 parent: int = 0, slot: int = -1) -> bytes:
    """One world object: the 276-byte head, the chunk table, the chunks."""
    table = struct.pack("<I", len(chunks)) + b"".join(
        struct.pack("<I", len(c)) for c in chunks) + b"".join(chunks)
    head = struct.pack("<I", ident) + name(archive, 128) + name(member, 128) \
        + struct.pack("<iiIi", parent, slot, len(table), 0)
    assert len(head) == save.RECORD_HEAD
    return head + table


def part(member: str, parent: int, attach: int, ident: int) -> bytes:
    return name("objects.rlb", 32) + name(member, 32) + struct.pack("<3i", parent, attach, ident)


def unit_chunks(position=(10.0, 20.0, 30.0)) -> list[bytes]:
    counts = bytes([1, 1, 1, 0, 0])  # parts, mesh, control; no wizard or behaviour
    parts = part("t_turret", 0, 3, 1) + part("e_gun", 1, 2, 2)
    control = struct.pack("<I4f3f", 0x10000FF0, 1.0, 0.0, 0.0, 0.0, *position) + bytes(8)
    return [counts, parts, struct.pack("<3f", 2.0, 2.0, 2.0), control]


def design_component(member: str, children: int) -> bytes:
    return name("objects.rlb", 32) + name(member, 32) + struct.pack("<Ii", 1, -1) \
        + name("Label", 32) + struct.pack("<Ii", 0, children)


def full_body(minds=(2, 1)) -> bytes:
    world = struct.pack("<II", 1, 12345) + bytes(40)
    world += world_record(0x11000000, "", "DATA\\MAPS\\X\\land", [])
    world += world_record(0x14000001, "objects.rlb", "R_L_01", unit_chunks())
    out = struct.pack("<I", len(world)) + world
    out += struct.pack("<i", len(minds))
    out += struct.pack("<i", 1) + name("1. Win", 255) + struct.pack("<ii", 1, 0)
    for count in minds:
        out += struct.pack("<i", 7) + struct.pack(f"<{count}i", *([5] + [-1] * (count - 1)))
    out += struct.pack("<i", 1) + bytes(save.EXTRA_RECORD)
    out += struct.pack("<i", 1) + struct.pack("<II", 0xF0F1, 0x1008000)
    out += design_component("R_L_01", 1) + design_component("t_turret", 0)
    out += struct.pack("<3i", 1, -1, -1) + struct.pack("<i", len(minds))
    for _ in minds:
        out += blob(bytes(save.AI_FIXED))
    return out


def test_the_whole_container_parses_given_the_minds():
    s = save.parse(build_save(body=full_body()), minds=[2, 1])
    assert s.complete
    assert s.clock == 12345
    assert [o.kind for o in s.objects] == [0x11, 0x14]
    unit = s.objects[1]
    assert unit.member == "R_L_01" and unit.serial == 1
    assert unit.counts == bytes([1, 1, 1, 0, 0])
    assert [(p.member, p.parent, p.attach, p.id) for p in unit.parts] == [
        ("t_turret", 0, 3, 1), ("e_gun", 1, 2, 2)]
    assert unit.scale == (2.0, 2.0, 2.0)
    assert unit.position == (10.0, 20.0, 30.0)
    assert unit.orientation == (1.0, 0.0, 0.0, 0.0)
    assert s.objectives == (save.Objective("1. Win", save.OBJECTIVE_DONE, 0),)
    assert s.clan_words == (7, 7)
    assert s.minds == ((5, -1), (5,))
    assert len(s.extras) == 1
    assert [c.ref.member for c in s.designs[0].components] == ["R_L_01", "t_turret"]
    assert s.tail == (1, -1, -1)
    assert [c.size for c in s.ai] == [save.AI_FIXED, save.AI_FIXED]


def test_without_the_minds_only_the_world_is_read():
    s = save.parse(build_save(body=full_body()))
    assert not s.complete
    assert len(s.objects) == 2
    assert s.objectives == ()


def test_the_wrong_mind_counts_do_not_end_on_the_last_byte():
    with pytest.raises(save.SaveFormatError):
        save.parse(build_save(body=full_body()), minds=[3, 1])


def test_a_world_record_that_lies_about_its_size_is_refused():
    body = bytearray(full_body())
    # the landscape record's "bytes that follow" word, inside the world
    at = 4 + save.WORLD_HEADER + save.RECORD_PARENT + 8
    body[at:at + 4] = struct.pack("<I", 9)
    with pytest.raises(save.SaveFormatError):
        save.parse(build_save(body=bytes(body)))


def blob(payload: bytes) -> bytes:
    """A length then that many bytes."""
    return struct.pack("<I", len(payload)) + payload


def test_a_lode_record_is_x_y_a_zero_found_type_and_amount():
    raw = struct.pack("<3fiIf", 1358.65, 601.11, 0.0, 1, save.LODE_TYPE, 1e13)
    lode = save.lode(raw)
    assert len(raw) == save.EXTRA_RECORD
    assert (round(lode.x, 2), round(lode.y, 2), lode.z, lode.found) == (1358.65, 601.11, 0.0, 1)
    assert lode.type == save.LODE_TYPE and lode.amount == pytest.approx(1e13, rel=1e-6)


def test_an_ai_state_is_its_counts_its_entries_and_slack_nothing_writes():
    problem = struct.pack("<7i", 14, 5, 0, 0, 3, -1, -1)
    variables = [7, 0x3F800000, 2]
    blob = (struct.pack("<i", 1) + problem
            + struct.pack("<i", len(variables)) + struct.pack(f"<{len(variables)}I", *variables)
            + struct.pack("<i", 525)
            + struct.pack("<i", 2) + struct.pack("<2i", 23, 25)
            + bytes([save.AI_FILL]) * save.AI_SLACK)
    assert len(blob) == save.AI_FIXED + 4 * len(variables) + save.AI_PROBLEM + 4 * 2
    state = save.ai_state(blob, len(variables))
    assert state.problems == ((14, 5, 0, 0, 3, -1, -1),)
    assert (state.variables, state.words, state.clock) == (3, tuple(variables), 525)
    assert state.reserved == (23, 25)
    assert state.slack == bytes([save.AI_FILL]) * save.AI_SLACK


def control(nodes=(), components=(), owner=0xFFFE, sign=0) -> bytes:
    """A control chunk as Control.dll:0x10017750 writes one to file."""
    out = bytearray(struct.pack("<I", save.CONTROL_FLAGS))
    out += bytes(save.CONTROL_NODES - 4)
    for index, life in nodes:
        out += struct.pack("<if", index, life)
    out += struct.pack("<i", -1)
    for index, body in components:
        out += struct.pack("<i", index) + body
    out += struct.pack("<i", -1)
    out += struct.pack("<4I", 1, 0, owner, sign)
    return bytes(out)


def test_a_control_chunk_reads_its_damaged_nodes_its_components_and_its_owner_word():
    # A round's: its node 0 at 0 and its seeker, a component of the head alone.
    seeker = struct.pack("<IIf", 0x1010000, 0x20, 1.0)
    blob = control(nodes=[(0, 0.0)], components=[(0, seeker)])
    assert len(blob) == save.CONTROL_SMALL + save.NODE_STEP + 4 + len(seeker)
    c = save.control_chunk(blob)
    assert c.nodes == ((0, 0.0),) and c.components == ((0, seeker),)
    assert (c.owner, c.sign) == (0xFFFE, 0)
    # A unit's gun, a turret and a plain item, last first, each sized by what its class writes.
    gun = struct.pack("<IIfif", 0x1010000, 1, 1.0, 12, 0.5)
    turret = struct.pack("<IIf3f", 0x1090000, 1, 1.0, 0.0, 0.5, 0.0)
    item = struct.pack("<IIff", 0x1010000, 1, 1.0, 0.25)
    c = save.control_chunk(control(components=[(2, gun), (1, turret), (0, item)], owner=1, sign=1))
    assert [len(b) for _, b in c.components] == [20, 24, 16] and c.owner == 1
    assert save.control_chunk(control()[:-1]) is None, "a chunk a byte short is not one"


def test_a_control_chunks_tail_is_the_batteries_fill_and_the_request_code():
    # A round's, with no battery: the device manager answers false and the writer's own
    # argument slot is written, the save's kind 0 under the to-file byte 1.
    c = save.control_chunk(control())
    assert c.fill_word == save.NO_FILL and c.fill is None and c.request == 0
    blob = control()[:-16] + struct.pack("<fIII", 0.75, 0, 1, 1)
    c = save.control_chunk(blob)
    assert c.fill == 0.75 and (c.request, c.owner, c.sign) == (0, 1, 1)


def test_a_component_head_is_its_state_word_its_level_and_what_it_emits():
    # A gun whose clip changed: its state, its level, the names it emits, then its own.
    names = name("weapon.rlb", 32) + name("bf_b_01", 32)
    body = struct.pack("<IIf", 0x1410000, 0x200, 0.5) + names + struct.pack("<if", 12, 0.5)
    head = save.component_head(body)
    assert (head.change, head.state, head.level) == (0x1410000, 0x200, 0.5)
    assert head.emits == ("weapon.rlb", "bf_b_01")
    c = save.control_chunk(control(components=[(0, body)]))
    assert c.heads[0].state == 0x200 and c.heads[0].emits == ("weapon.rlb", "bf_b_01")
    plain = save.component_head(struct.pack("<IIff", 0x1010000, save.COMPONENT_STATE_DEFAULT,
                                            1.0, 0.25))
    assert plain.state == save.COMPONENT_STATE_DEFAULT and plain.emits is None


class _Record:
    def __init__(self, type_id: int, tag: str = "") -> None:
        self.type_id, self.tag = type_id, tag


def test_a_components_index_is_its_controllers_record_then_its_external_parts():
    chassis = [_Record(19, "slot"), _Record(15, "slot"), _Record(3)]
    gun, clip, battery = [_Record(2)], [_Record(2, "clip")], [_Record(19, "i_pws")]
    table = {"R_L_01": ("BTLU", chassis), "e_gun": ("EXTO", gun),
             "i_pws": ("INTO", battery), "clip": ("INTO", clip)}
    parts = [save.Part("objects.rlb", "i_pws", 0, 0, 1),     # fills the chassis's slot 0
             save.Part("objects.rlb", "e_gun", 0, 4, 2),     # appends its record
             save.Part("objects.rlb", "clip", 2, 0, 3)]      # the gun's own slot 0
    records = save.component_records("R_L_01", parts, table.get)
    assert [made.type_id for made, _ in records] == [19, 15, 3, 2]
    assert [again.tag for _, again in records] == ["i_pws", "slot", "", "clip"]
    assert save.component_records("nothing", parts, table.get) is None


def test_a_behaviours_logic_orders_and_resources_are_read_word_for_word():
    data = struct.pack("<IIiII", 0, save.LOGIC_SAVE, 25, 0x1008000, 1)
    logic = save.logic(data)
    assert (logic.unset, logic.kind, logic.logical_id, logic.type, logic.clan) == (
        0, save.LOGIC_SAVE, 25, 0x1008000, 1)
    # A patrol by place, as a script gives it, behind the word nothing writes.
    packet = struct.pack("<IiII", 4, 100, 0, 0x202) + struct.pack("<2f", 496.0, 717.0)
    packet = packet.ljust(0x110, b"\0") + struct.pack("<5fif", 0, 1, 2, 3, 0, -1, 0)
    packet += struct.pack("<4f", 0.7, 0.5, 0.8, 0.5)
    assert len(packet) == save.ORDER_PACKET
    record = save.order(struct.pack("<I", 0) + packet)
    assert (record.order, record.parameter, record.target_kind) == (4, 100, 0x202)
    assert record.place == (496.0, 717.0) and record.unit == -1 and record.radius == 0
    assert record.centre == (1.0, 2.0, 3.0)
    assert [round(f, 2) for f in record.floats] == [0.7, 0.5, 0.8, 0.5]
    ore = save.resource(struct.pack("<IIff", 0, save.ORE_PROPERTY, 2000.0, 176.5))
    assert (ore.property, ore.most, ore.value) == (save.ORE_PROPERTY, 2000.0, 176.5)
