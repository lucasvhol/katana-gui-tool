/**
 * Stable names for the generated bindings. Values received from Rust use the
 * `_Serialize` shapes; they are also valid as inputs.
 */
import type {
  Action_Serialize,
  Intent_Deserialize,
  Layer_Serialize,
  Mod as GenMod,
  Problem_Serialize,
  Project_Serialize,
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
