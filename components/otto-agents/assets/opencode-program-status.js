// rendered by otto-agents from opencode-program-status.js; edits are overwritten
//
// Tells the terminal what opencode is doing, as an OSC 7501 program status:
// the report Claude Code makes on its own. herdr-core reads it off the
// terminal, so a herdr terminal shows opencode working, waiting or done
// wherever it was started, by Otto or by hand in a shell. It also labels the
// herdr terminal with the session opencode shows (`otto.opencode_session`),
// so Otto finds the session of an opencode started by hand.
//
// herdr's own opencode integration reports to herdr-app's socket instead,
// which only a herdr-app pane (`HERDR_ENV=1`) has; there the status stays
// quiet.

import { spawn } from "node:child_process";
import { closeSync, openSync, writeSync } from "node:fs";

const APP = "opencode";

const STATE_BY_STATUS = new Map([
  ["idle", "idle"],
  ["active", "working"],
  ["busy", "working"],
  ["pending", "working"],
  ["retry", "working"],
  ["running", "working"],
  ["streaming", "working"],
  ["working", "working"],
]);

// What a subagent's session does only counts when it waits on the person.
const CHILD_STATES = new Map([
  ["permission.asked", "blocked"],
  ["question.asked", "blocked"],
  ["permission.replied", "working"],
  ["question.replied", "working"],
  ["question.rejected", "working"],
]);

let tty;
let reported;
let labelled;

// Labels the herdr terminal with the session, once per session.
function label(session) {
  if (typeof session !== "string" || session === labelled) return;
  labelled = session;
  try {
    const hc = spawn(
      "hc",
      ["label", process.env.HC_TERMINAL_ID, `otto.opencode_session=${session}`],
      { stdio: "ignore" },
    );
    hc.on("error", () => {});
    hc.unref();
  } catch {
    // No hc: Otto finds the session by its title instead.
  }
}

function report(state) {
  if (process.env.HERDR_ENV === "1") return;
  // A turn that ends is finished work waiting to be seen, as Claude Code
  // reports it; idle before any turn is just idle.
  if (state === "idle" && reported !== undefined && reported !== "idle") state = "done";
  if (state === reported) return;
  try {
    tty ??= openSync("/dev/tty", "w");
    // One write, so the sequence never lands inside a frame the TUI draws.
    writeSync(tty, `\x1b]7501;state=${state}:app=${APP}\x07`);
    reported = state;
  } catch {
    // No terminal to tell: a server run in the background.
    if (tty !== undefined) {
      try {
        closeSync(tty);
      } catch {}
    }
    tty = undefined;
  }
}

function stateOf(status) {
  const kind = typeof status === "string" ? status : status?.type;
  return typeof kind === "string" ? STATE_BY_STATUS.get(kind.toLowerCase()) : undefined;
}

// Whether this process is the opencode a person runs in the terminal, not a
// server others attach to.
function inTerminal() {
  const command = process.argv.slice(2).find((arg) => !arg.startsWith("-"));
  return !["serve", "web", "acp", "attach"].includes(command);
}

export const OttoProgramStatus = async () => {
  if (!process.env.HC_TERMINAL_ID || !inTerminal()) {
    return {};
  }
  const children = new Set();
  return {
    "chat.message": async ({ sessionID }) => {
      if (children.has(sessionID)) return;
      label(sessionID);
      report("working");
    },
    event: async ({ event }) => {
      const type = event?.type;
      const properties = event?.properties ?? {};
      const info = properties.info;
      if (info?.id && info.parentID) children.add(info.id);
      const session = properties.sessionID;
      if (session && children.has(session)) {
        const state = CHILD_STATES.get(type);
        if (state) report(state);
        return;
      }
      switch (type) {
        case "session.status": {
          const state = stateOf(properties.status);
          if (state) report(state);
          break;
        }
        case "permission.replied":
        case "question.replied":
        case "question.rejected":
        case "session.compacted":
          report("working");
          break;
        case "permission.asked":
        case "question.asked":
        case "session.error":
          report("blocked");
          break;
        case "session.idle":
          report("idle");
          break;
        default:
          break;
      }
    },
  };
};

export default {
  id: "otto.program-status",
  server: OttoProgramStatus,
  setup() {},
};
