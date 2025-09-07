use anyhow::Result;
use yazi_parser::mgr::SuspendOpt;
use yazi_shared::event::Data;
use yazi_macro::{emit, succ};

use crate::{Actor, Ctx};

pub struct Suspend;

impl Actor for Suspend {
	type Options = SuspendOpt;

	const NAME: &str = "suspend";

	fn act(_: &mut Ctx, opt: Self::Options) -> Result<Data> {
		let event = opt.into();
		emit!(Suspend(event));
		#[cfg(unix)]
		if !yazi_shared::session_leader() {
			unsafe {
        let ppid = libc::getppid();
        libc::kill(ppid, 31);
				libc::raise(libc::SIGTSTP);
			}
		}
		succ!();
	}
}
