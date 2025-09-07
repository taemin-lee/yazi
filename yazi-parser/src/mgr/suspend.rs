use mlua::{FromLua, IntoLua, Lua, LuaSerdeExt, Value};
use serde::{Deserialize, Serialize};
use yazi_shared::event::{CmdCow, Data, EventSuspend};

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct SuspendOpt {
	pub code:        i32,
	pub no_cwd_file: bool,
}

impl From<CmdCow> for SuspendOpt {
	fn from(c: CmdCow) -> Self {
		Self {
			code:        c.get("code").and_then(Data::as_i32).unwrap_or_default(),
			no_cwd_file: c.bool("no-cwd-file"),
		}
	}
}

impl From<SuspendOpt> for EventSuspend {
	fn from(value: SuspendOpt) -> Self {
		Self { code: value.code, no_cwd_file: value.no_cwd_file, ..Default::default() }
	}
}

impl FromLua for SuspendOpt {
	fn from_lua(value: Value, lua: &Lua) -> mlua::Result<Self> { lua.from_value(value) }
}

impl IntoLua for SuspendOpt {
	fn into_lua(self, lua: &Lua) -> mlua::Result<Value> { lua.to_value(&self) }
}
