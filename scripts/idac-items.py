#!/usr/bin/env python3
"""Writes crates/initiald-core/src/profile/items.rs: the item ids of Initial D
THE ARCADE Season 3 and 5 that the profile editor may unlock, read from the
player's own dump (read only; nothing of it is copied but the id numbers).

    python3 -I scripts/idac-items.py <Season 3 folder> <Season 5 folder> > items.rs

Each season folder is the dump's top folder (the one with `App/`). The ids
come from the game's Unreal data tables in the main pak
(`GameProject-WindowsNoEditor.pak`, unencrypted index); the patch pak
(`..._0_P.pak`) has an encrypted index and is not read, so items only the
patch adds are not listed (the editor never unlocks an id it does not know).
See docs/RESEARCH.md, "THE ARCADE profile editor".

Rules (each from the tables, checked against a real card on 2026-12-14):
- avatar parts: the row's index in `DT_AvatarSystemItem_<Part>` (the game's
  default avatars `DT_AvatarDefault` and a new card's owned bits agree);
  rows whose ItemID says DUMMY / Dummy or whose rarity is NONE are skipped;
- titles: `DT_TitleData.TitleID`, without the unnamed title 0;
- chat stamps: `DT_ChatStamp` stamp id, without the ones named "Dummy";
- keyholders: `DT_MirrorAccessory` row number, without 0 (none) and the
  reserved slots (names with 予備);
- paper cups: `DT_RaceCup` row number, without 0 (none);
- meters: `DT_RaceParam_Meter` row number;
- aura shape and colour: the panel order of `DT_MenuParam_AuraCustomize`
  (the ones the customize screen offers), as their enum index (the row
  number of `DT_AuraShapeInfo` / `DT_AuraColorInfo` minus 1);
- aura white lines: `DT_AuraWhiteLineTable.AuraWhiteLineId` 1 and up;
- start menu backgrounds: `DT_StartMenuBG.ID`.
bgm, dx_color and under_neon have no table here: `give` only.
"""
import os
import re
import struct
import sys
import zlib

# Bits of each stock list, from the game's inventory constructors (S5 3.10.00:
# 0x1406638b0 avatar, 0x140668610 the others, 0x140666790 stamps; S3 2.31.00: near
# 0x140605f00, 0x140658eab and 0x140657260), mapped to the JSON names by the
# inventory-to-stock_obj copy (S5 0x140681060, S3 near 0x1406705cf).
AVATAR = ["face", "eye", "mouth", "hair", "glasses", "face_accessory", "body",
          "body_accessory", "behind", "bg", "effect", "special"]
AVATAR_TABLE = {"face": "Face", "eye": "Eye", "mouth": "Mouth", "hair": "Hair",
                "glasses": "Glasses", "face_accessory": "FaceAccessory", "body": "Body",
                "body_accessory": "BodyAccessory", "behind": "Behind", "bg": "BG",
                "effect": "Effect", "special": "Special"}
BITS = {
    "S3": dict(mytitle=0x1300, avatar_face=0x340, avatar_eye=0x400, avatar_mouth=0xa0,
               avatar_hair=0x4c0, avatar_glasses=0xa0, avatar_face_accessory=0xa0,
               avatar_body=0x220, avatar_body_accessory=0xa0, avatar_behind=0xa0,
               avatar_bg=0x100, avatar_effect=0xa0, avatar_special=0xa0, stamp=0x460,
               keyholder=0x5dc, papercup=0x40, tachometer=0x100, aura=0x40, aura_color=0x40,
               aura_line=0x40, bgm=0x40, dx_color=0x200, start_menu_bg=0x40, under_neon=0x100),
    "S5": dict(mytitle=0x1300, avatar_face=0x340, avatar_eye=0x400, avatar_mouth=0xa0,
               avatar_hair=0x4c0, avatar_glasses=0xa0, avatar_face_accessory=0xa0,
               avatar_body=0x340, avatar_body_accessory=0xa0, avatar_behind=0xa0,
               avatar_bg=0x1c0, avatar_effect=0xa0, avatar_special=0xa0, stamp=0x5e0,
               keyholder=0x5dc, papercup=0x40, tachometer=0x100, aura=0x40, aura_color=0x40,
               aura_line=0x40, bgm=0x100, dx_color=0x200, start_menu_bg=0x40, under_neon=0x100),
}
ORDER = ["mytitle"] + ["avatar_" + a for a in AVATAR] + [
    "stamp", "keyholder", "papercup", "tachometer", "aura", "aura_color", "aura_line",
    "bgm", "dx_color", "start_menu_bg", "under_neon"]


class Pak:
    def __init__(self, path):
        self.h = open(path, "rb")
        size = os.path.getsize(path)
        self.h.seek(size - 300)
        tail = self.h.read()
        i = tail.rfind(struct.pack("<I", 0x5A6F12E1))
        if tail[i - 1] != 0:
            sys.exit(f"{path}: encrypted index")
        off, length = struct.unpack("<QQ", tail[i + 8:i + 24])
        self.h.seek(off)
        d = self.h.read(length)
        self.entries = {}
        r = Reader(d)
        r.fstr()
        for _ in range(r.u32()):
            name = r.fstr()
            o, s, us, comp = r.u64(), r.u64(), r.u64(), r.u32()
            r.p += 20
            blocks = [(r.u64(), r.u64()) for _ in range(r.u32())] if comp else []
            r.p += 5
            self.entries[name] = (o, s, us, comp, blocks)

    def read(self, name):
        o, s, us, comp, blocks = self.entries[name]
        head = 53 + (4 + 16 * len(blocks) if comp else 0)
        if not comp:
            self.h.seek(o + head)
            return self.h.read(s)
        out = b""
        for a, b in blocks:
            self.h.seek(o + a)
            out += zlib.decompress(self.h.read(b - a))
        assert len(out) == us, name
        return out


class Reader:
    def __init__(self, d, names=None):
        self.d, self.p, self.names = d, 0, names

    def take(self, fmt):
        v = struct.unpack_from(fmt, self.d, self.p)
        self.p += struct.calcsize(fmt)
        return v[0]

    def u32(self):
        return self.take("<I")

    def i32(self):
        return self.take("<i")

    def u64(self):
        return self.take("<Q")

    def fstr(self):
        n = self.i32()
        if n < 0:
            s = self.d[self.p:self.p - 2 * n].decode("utf-16-le")
            self.p -= 2 * n
        else:
            s = self.d[self.p:self.p + n].decode("utf-8", "replace")
            self.p += n
        return s.rstrip("\0")

    def fname(self):
        i, n = self.i32(), self.i32()
        return self.names[i] if n == 0 else f"{self.names[i]}_{n - 1}"


def names_of(asset):
    r = Reader(asset)
    assert r.u32() == 0x9E2A83C1
    if r.i32() != -4:
        r.i32()
    r.i32(), r.i32()
    n = r.i32()
    r.p += 20 * n
    r.i32(), r.fstr(), r.u32()
    count, off = r.i32(), r.i32()
    r.p = off
    out = []
    for _ in range(count):
        out.append(r.fstr())
        r.p += 4
    return out


def props(r, end):
    out = {}
    while r.p < end:
        name = r.fname()
        if name == "None":
            return out
        kind, size, _ = r.fname(), r.i32(), r.i32()
        extra = None
        if kind == "StructProperty":
            extra = r.fname()
            r.p += 16
        elif kind == "BoolProperty":
            extra = r.take("<B")
        elif kind in ("ByteProperty", "EnumProperty", "ArrayProperty", "SetProperty"):
            extra = r.fname()
        elif kind == "MapProperty":
            r.fname(), r.fname()
        if r.take("<B"):
            r.p += 16
        start = r.p
        key = re.sub(r"_\d+_[0-9A-F]{32}$", "", name)
        v = None
        if kind == "IntProperty":
            v = r.i32()
        elif kind == "FloatProperty":
            v = r.take("<f")
        elif kind == "BoolProperty":
            v = bool(extra)
        elif kind in ("NameProperty", "EnumProperty"):
            v = r.fname()
        elif kind == "StrProperty":
            v = r.fstr()
        elif kind == "TextProperty":
            r.u32()
            history = r.take("<b")
            if history == -1:
                v = r.fstr() if r.i32() else ""
            elif history == 0:
                r.fstr(), r.fstr()
                v = r.fstr()
        elif kind == "ArrayProperty" and extra in ("NameProperty", "EnumProperty"):
            v = [r.fname() for _ in range(r.i32())]
        elif kind == "StructProperty" and extra not in (
                "Vector", "LinearColor", "Color", "Vector2D", "Guid", "SoftObjectPath",
                "Rotator", "DateTime", "Timespan", "IntPoint"):
            v = props(r, start + size)
        r.p = start + size
        out[key] = v
    return out


def table(pak, path):
    asset = pak.read(path + ".uasset")
    r = Reader(pak.read(path + ".uexp"), names_of(asset))
    props(r, len(r.d))
    r.p += 4
    rows = []
    for _ in range(r.i32()):
        name = r.fname()
        row = props(r, len(r.d))
        row["_row"] = name
        rows.append(row)
    return rows


def season(folder):
    base = os.path.join(folder, "App/DAC/WindowsNoEditor/GameProject/Content/Paks")
    pak = Pak(os.path.join(base, "GameProject-WindowsNoEditor.pak"))
    t = lambda p: table(pak, "../../../GameProject/Content/IND/DataTable/" + p) \
        if "../../../GameProject/Content/IND/DataTable/" + p + ".uasset" in pak.entries \
        else table(pak, "GameProject/Content/IND/DataTable/" + p)
    ids = {}
    for part in AVATAR:
        rows = t(f"Avatar/DataTable/DT_AvatarSystemItem_{AVATAR_TABLE[part]}")
        ids["avatar_" + part] = [
            i for i, r in enumerate(rows)
            if "dummy" not in str(r.get("ItemID", "")).lower()
            and not str(r.get("Rarity", "")).endswith("::NONE")]
    ids["mytitle"] = [r["TitleID"] for r in t("Title/Table/DT_TitleData") if r.get("TitleName")]
    ids["stamp"] = [r["スタンプID"] for r in t("CahtStamp/DT_ChatStamp")
                    if r.get("スタンプ名") and r["スタンプ名"].lower() != "dummy"]
    ids["keyholder"] = [int(r["_row"]) for r in t("MirrorAccessory/DT_MirrorAccessory")
                        if int(r["_row"]) != 0 and "予備" not in r.get("Name", "")]
    ids["papercup"] = [int(r["_row"]) for r in t("Sequence/Race/Cup/DT_RaceCup") if int(r["_row"]) != 0]
    ids["tachometer"] = [int(r["_row"]) for r in t("Sequence/Race/DT_RaceParam_Meter")]
    menu = t("Sequence/Menu/DT_MenuParam_AuraCustomize")[0]
    shapes = {r["AuraShapeType"]: int(r["_row"]) - 1 for r in t("Effect/Tables/DT_AuraShapeInfo")}
    colors = {r["AuraColorType"]: int(r["_row"]) - 1 for r in t("Effect/Tables/DT_AuraColorInfo")}
    order = {k: v for k, v in menu.items() if isinstance(v, list)}
    shape_key = next(k for k, v in order.items() if v and v[0].startswith("EAuraShapeType"))
    color_key = next(k for k, v in order.items() if v and v[0].startswith("EAuraColorType"))
    ids["aura"] = [shapes[s] for s in order[shape_key]]
    ids["aura_color"] = [colors[c] for c in order[color_key]]
    ids["aura_line"] = [r["AuraWhiteLineId"] for r in t("Effect/Tables/DT_AuraWhiteLineTable")
                        if r["AuraWhiteLineId"] > 0]
    ids["start_menu_bg"] = [r["ID"] for r in t("StartMenuBG/DT_StartMenuBG")]
    return ids


def ranges(ids):
    ids = sorted(set(ids))
    out, i = [], 0
    while i < len(ids):
        j = i
        while j + 1 < len(ids) and ids[j + 1] == ids[j] + 1:
            j += 1
        out.append((ids[i], ids[j]))
        i = j + 1
    return out


def main():
    print("// @generated by scripts/idac-items.py from the players' own dumps of Initial D")
    print("// THE ARCADE Season 3 (2.31.00 Rev. 1) and Season 5 (3.10.00 Rev. 1): item id")
    print("// numbers only. Do not edit by hand.")
    print()
    print("use super::List;")
    for label, folder in zip(["S3", "S5"], sys.argv[1:3]):
        ids = season(folder)
        print()
        print(f"pub const {label}: &[List] = &[")
        for key in ORDER:
            bits = BITS[label][key]
            known = ids.get(key, [])
            bad = [i for i in known if i >= bits]
            if bad:
                sys.exit(f"{label} {key}: ids {bad} beyond {bits} bits")
            rs = ", ".join(f"({a}, {b})" for a, b in ranges(known))
            new = "false" if key == "under_neon" else "true"
            print(f"    List {{ key: \"{key}\", has_new: {new}, bits: {bits}, known: &[{rs}] }},")
        print("];")


main()
