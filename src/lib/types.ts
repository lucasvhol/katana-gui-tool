/**
 * Stable names for the generated bindings. Values received from Rust use the
 * `_Serialize` shapes; they are also valid as inputs.
 */
import type {
  Action_Serialize,
  Intent_Deserialize,
  KanataInfo_Serialize,
  Layer_Serialize,
  LogLine as GenLogLine,
  Mod as GenMod,
  Problem_Serialize,
  Project_Serialize,
  RunnerEvent_Serialize,
  RunnerMode as GenRunnerMode,
  RunnerSnapshot_Serialize,
  RunnerState_Serialize,
  RunnerStatus_Serialize,
  SaveOutcome as GenSaveOutcome,
  Settings_Serialize,
  Snapshot_Serialize,
} from './bindings';

export type Action = Action_Serialize;
export type Intent = Intent_Deserialize;
export type Layer = Layer_Serialize;
export type Mod = GenMod;
export type Problem = Problem_Serialize;
export type Project = Project_Serialize;
export type Snapshot = Snapshot_Serialize;

export type ActionKind = Action['kind'];

export type KanataInfo = KanataInfo_Serialize;
export type LogLine = GenLogLine;
export type RunnerEvent = RunnerEvent_Serialize;
export type RunnerMode = GenRunnerMode;
export type RunnerSnapshot = RunnerSnapshot_Serialize;
export type RunnerState = RunnerState_Serialize;
export type RunnerStatus = RunnerStatus_Serialize;
export type SaveOutcome = GenSaveOutcome;
export type Settings = Settings_Serialize;
