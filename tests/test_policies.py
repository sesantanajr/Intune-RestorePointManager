"""Static checks of the ADMX/ADML files (XML consistency only; not an Intune import).

python3 -m unittest discover -s tests -v
"""
from __future__ import annotations

import re
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NS = {"p": "http://schemas.microsoft.com/GroupPolicy/2006/07/PolicyDefinitions"}
ADMX = ROOT / "policies" / "RestorePointManager.admx"
ADMLS = {
    "en-US": ROOT / "policies" / "en-US" / "RestorePointManager.adml",
    "pt-BR": ROOT / "policies" / "pt-BR" / "RestorePointManager.adml",
}
KEY = r"SOFTWARE\Policies\Jornada365\RestorePointManager"
# Values read by the engine (src/RestorePointManager.ps1, Get-RpmPolicy).
ENGINE_VALUES = {
    "Enabled", "NameTemplate", "DateFormat", "TimeFormat", "RestorePointType", "Frequency", "IntervalHours",
    "TimeOfDay", "DayOfWeek", "DayOfMonth", "CreateAtStartup", "EnsureSystemProtection", "MaxStoragePercent",
    "MaxRestorePoints", "SkipOnBattery", "SkipIfRecentMinutes",
}


def ref(value: str, kind: str) -> str:
    match = re.fullmatch(r"\$\(" + kind + r"\.([A-Za-z0-9_]+)\)", value)
    assert match, f"bad {kind} reference {value!r}"
    return match.group(1)


class AdmxTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.admx = ET.parse(ADMX).getroot()
        cls.adml = {lang: ET.parse(path).getroot() for lang, path in ADMLS.items()}

    def strings_used(self) -> set[str]:
        used = set()
        for el in self.admx.iter():
            for attr in ("displayName", "explainText"):
                if attr in el.attrib:
                    used.add(ref(el.attrib[attr], "string"))
        return used

    def presentations_used(self) -> dict[str, set[str]]:
        result = {}
        for policy in self.admx.iterfind(".//p:policy", NS):
            if "presentation" in policy.attrib:
                ids = {el.attrib["id"] for el in policy.find("p:elements", NS)}
                result[ref(policy.attrib["presentation"], "presentation")] = ids
        return result

    def test_self_contained(self):
        self.assertIsNone(self.admx.find("p:policyNamespaces/p:using", NS), "Intune import needs no 'using'")

    def test_registry_location_allowed_by_intune(self):
        for policy in self.admx.iterfind(".//p:policy", NS):
            self.assertEqual(policy.attrib["key"], KEY)
            self.assertEqual(policy.attrib["class"], "Machine")
            for el in policy.iter():
                self.assertNotIn("key", {k for k in el.attrib if el is not policy}, "elements must not override the key")

    def test_value_names_match_engine(self):
        names = set()
        for policy in self.admx.iterfind(".//p:policy", NS):
            if "valueName" in policy.attrib:
                names.add(policy.attrib["valueName"])
            elements = policy.find("p:elements", NS)
            if elements is not None:
                names.update(el.attrib["valueName"] for el in elements)
        self.assertEqual(names, ENGINE_VALUES)
        engine = (ROOT / "src" / "RestorePointManager.ps1").read_text(encoding="utf-8")
        for name in ENGINE_VALUES:
            self.assertIn(f"-Name '{name}'", engine, name)

    def test_every_language_has_all_strings_and_presentations(self):
        used = self.strings_used()
        pres = self.presentations_used()
        for lang, root in self.adml.items():
            with self.subTest(lang=lang):
                ids = {s.attrib["id"] for s in root.iterfind(".//p:stringTable/p:string", NS)}
                self.assertEqual(used - ids, set(), "missing strings")
                self.assertEqual(ids - used, set(), "unused strings")
                table = {p.attrib["id"]: p for p in root.iterfind(".//p:presentationTable/p:presentation", NS)}
                self.assertEqual(set(table), set(pres))
                for pid, element_ids in pres.items():
                    refs = {el.attrib["refId"] for el in table[pid] if "refId" in el.attrib}
                    self.assertEqual(refs, element_ids, pid)

    def test_dropdown_defaults_in_range(self):
        enums = {el.attrib["id"]: len(el.findall("p:item", NS)) for el in self.admx.iterfind(".//p:enum", NS)}
        for lang, root in self.adml.items():
            for dd in root.iterfind(".//p:dropdownList", NS):
                with self.subTest(lang=lang, dropdown=dd.attrib["refId"]):
                    self.assertLess(int(dd.attrib["defaultItem"]), enums[dd.attrib["refId"]])

    def test_decimal_defaults_in_range(self):
        limits = {el.attrib["id"]: (int(el.attrib["minValue"]), int(el.attrib["maxValue"]))
                  for el in self.admx.iterfind(".//p:decimal", NS) if "id" in el.attrib}
        for lang, root in self.adml.items():
            for box in root.iterfind(".//p:decimalTextBox", NS):
                low, high = limits[box.attrib["refId"]]
                self.assertTrue(low <= int(box.attrib["defaultValue"]) <= high, (lang, box.attrib["refId"]))

    def test_text_defaults_fit_max_length(self):
        limits = {el.attrib["id"]: int(el.attrib["maxLength"]) for el in self.admx.iterfind(".//p:text", NS)}
        for lang, root in self.adml.items():
            for box in root.iterfind(".//p:textBox", NS):
                default = box.find("p:defaultValue", NS)
                self.assertIsNotNone(default)
                self.assertLessEqual(len(default.text or ""), limits[box.attrib["refId"]])

    def test_intune_pt_br_copy_is_current(self):
        copy = ROOT / "policies" / "intune-pt-BR" / "RestorePointManager.adml"
        self.assertEqual(copy.read_bytes(), ADMLS["pt-BR"].read_bytes(), "run python3 tools/build.py")


if __name__ == "__main__":
    unittest.main()
