use yazi_boot::ARGS;
use yazi_fs::provider::local::Local;
use yazi_shared::event::EventSuspend;
use anyhow::Result;
use yazi_shared::event::Data;
use yazi_macro::succ;

use crate::app::App;

impl App {
	pub(crate) fn suspend(&mut self, opt: EventSuspend) -> Result<Data> {
		//self.core.tasks.shutdown();
		//self.core.mgr.shutdown();

		futures::executor::block_on(async {
			_ = futures::join!(
				//yazi_dds::shutdown(),
				//yazi_dds::STATE.drain(),
				self.cwd_to_file2(opt.no_cwd_file),
				//self.selected_to_file(opt.selected)
			);
		});

    succ!();

		//self.core.active_mut().preview.reset_image();
		//self.term = None;
		//self.signals.stop(opt.tx);
		//succ!();

		//Term::goodbye(|| opt.code);
		//panic!("Suspend\n");
	}

	async fn cwd_to_file2(&self, no: bool) {
		if let Some(p) = ARGS.cwd_file.as_ref().filter(|_| !no) {
			let cwd = self.core.mgr.cwd().os_str();
			Local::write(p, cwd.as_encoded_bytes()).await.ok();
		}
	}

}
