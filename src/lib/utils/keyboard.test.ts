import assert from "node:assert/strict";
import {
  formatKeyCombination,
  getKeyName,
  isOnlyModifiers,
  keycapLabel,
  keycapLabels,
} from "./keyboard";

const keyboardEvent = (value: { code?: string; key?: string }): KeyboardEvent =>
  value as KeyboardEvent;

const compoundKeys = [
  ["ScrollLock", "scrolllock", "Scroll Lock"],
  ["CapsLock", "capslock", "Caps Lock"],
  ["NumLock", "numlock", "Num Lock"],
  ["PageUp", "pageup", "Page Up"],
  ["PageDown", "pagedown", "Page Down"],
  ["PrintScreen", "printscreen", "Print Screen"],
] as const;

for (const [code, stored, displayed] of compoundKeys) {
  assert.equal(getKeyName(keyboardEvent({ code })), stored);
  assert.equal(formatKeyCombination(stored, "linux"), displayed);
}

assert.equal(getKeyName(keyboardEvent({ key: "CapsLock" })), "capslock");
assert.equal(
  getKeyName(keyboardEvent({ code: "AudioVolumeUp" })),
  "audiovolumeup",
);

// Left and right modifiers can be told apart.
assert.deepEqual(keycapLabels("command_right", "macos"), ["Right ⌘"]);
assert.deepEqual(keycapLabels("command_left", "macos"), ["Left ⌘"]);
assert.deepEqual(keycapLabels("command_left+space", "macos"), [
  "Left ⌘",
  "Space",
]);
assert.deepEqual(keycapLabels("command", "macos"), ["⌘"]);
assert.deepEqual(keycapLabels("command+space", "macos"), ["⌘", "Space"]);
assert.deepEqual(keycapLabels("option_right+space", "macos"), [
  "Right ⌥",
  "Space",
]);
assert.equal(keycapLabel("command_right", "macos"), "Right ⌘");
assert.equal(keycapLabel("command_left", "windows"), "Left ⊞");
assert.equal(
  formatKeyCombination("option_left+shift", "macos"),
  "Left Option + Shift",
);
assert.equal(isOnlyModifiers(["command_right"]), true);
assert.equal(isOnlyModifiers(["command_left", "space"]), false);

console.log("keyboard: all assertions passed");
