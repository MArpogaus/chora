//! A tool that reads and sets the clipboard without a window, as
//! wl-clipboard and a clipboard history do, over both protocols for it.

use std::{io::Write, os::fd::AsFd, os::unix::net::UnixStream, time::Duration};

use super::{App, Core, Wayland};
use wayland_client::{
    Connection, Dispatch, QueueHandle, delegate_noop, event_created_child,
    protocol::wl_registry::WlRegistry,
};
use wayland_protocols::ext::data_control::v1::client::{
    ext_data_control_device_v1::{self, ExtDataControlDeviceV1},
    ext_data_control_manager_v1::ExtDataControlManagerV1,
    ext_data_control_offer_v1::ExtDataControlOfferV1,
    ext_data_control_source_v1::{self, ExtDataControlSourceV1},
};
use wayland_protocols_wlr::data_control::v1::client::{
    zwlr_data_control_device_v1::{self, ZwlrDataControlDeviceV1},
    zwlr_data_control_manager_v1::ZwlrDataControlManagerV1,
    zwlr_data_control_offer_v1::ZwlrDataControlOfferV1,
    zwlr_data_control_source_v1::{self, ZwlrDataControlSourceV1},
};

/// The type that the tool sets and reads.
const TEXT: &str = "text/plain";

/// The protocols of the tool, and what it last heard.
#[derive(Default)]
pub struct Tool {
    ext: Option<ExtDataControlManagerV1>,
    wlr: Option<ZwlrDataControlManagerV1>,
    /// The registry and the names of the globals of the clipboard.
    globals: Vec<(WlRegistry, u32, String)>,
    /// What the tool answers when a client pastes.
    text: String,
    /// The clipboard as the core last told it.
    offer: Option<Offer>,
}

/// The clipboard as one of the protocols offers it.
enum Offer {
    Ext(ExtDataControlOfferV1),
    Wlr(ZwlrDataControlOfferV1),
}

impl Tool {
    /// Binds a global when it is one of the clipboard.
    pub fn bind(
        &mut self,
        registry: &WlRegistry,
        (name, interface): (u32, &str),
        qh: &QueueHandle<App>,
    ) {
        if interface.contains("data_control") {
            let global = (registry.clone(), name, interface.to_owned());
            self.globals.push(global);
        }
        match interface {
            "ext_data_control_manager_v1" => self.ext = Some(registry.bind(name, 1, qh, ())),
            "zwlr_data_control_manager_v1" => self.wlr = Some(registry.bind(name, 2, qh, ())),
            _ => {}
        }
    }
}

impl Wayland {
    /// Binds the globals of the clipboard that the core told before, as a
    /// program does at its first copy.
    pub fn binds_the_clipboard_late(&mut self) {
        let qh = self.queue.handle();
        for (registry, name, interface) in self.app.tool.globals.clone() {
            self.app.tool.bind(&registry, (name, &interface), &qh);
        }
    }

    /// Sets the clipboard to a text, over the wlr protocol or the ext one.
    pub fn copies(&mut self, core: &mut Core, wlr: bool, text: &str) {
        let qh = self.queue.handle();
        let seat = self.app.seat.as_ref().expect("wl_seat");
        text.clone_into(&mut self.app.tool.text);
        if wlr {
            let manager = self.app.tool.wlr.as_ref().expect("the wlr protocol");
            let source = manager.create_data_source(&qh, ());
            source.offer(TEXT.into());
            let device = manager.get_data_device(seat, &qh, ());
            device.set_selection(Some(&source));
        } else {
            let manager = self.app.tool.ext.as_ref().expect("the ext protocol");
            let source = manager.create_data_source(&qh, ());
            source.offer(TEXT.into());
            let device = manager.get_data_device(seat, &qh, ());
            device.set_selection(Some(&source));
        }
        self.roundtrip(core);
    }

    /// Asks for the text of the clipboard; its owner writes it to the
    /// stream, which ends at once when the clipboard is empty.
    pub fn pastes(&mut self, core: &mut Core, wlr: bool) -> UnixStream {
        let qh = self.queue.handle();
        let seat = self.app.seat.as_ref().expect("wl_seat");
        self.app.tool.offer = None;
        if wlr {
            let manager = self.app.tool.wlr.as_ref().expect("the wlr protocol");
            manager.get_data_device(seat, &qh, ());
        } else {
            let manager = self.app.tool.ext.as_ref().expect("the ext protocol");
            manager.get_data_device(seat, &qh, ());
        }
        self.roundtrip(core);
        let (ours, theirs) = UnixStream::pair().expect("a socket pair");
        ours.set_read_timeout(Some(Duration::from_secs(5)))
            .expect("a timeout");
        match &self.app.tool.offer {
            None => {}
            Some(Offer::Ext(offer)) => offer.receive(TEXT.into(), theirs.as_fd()),
            Some(Offer::Wlr(offer)) => offer.receive(TEXT.into(), theirs.as_fd()),
        }
        self.roundtrip(core);
        ours
    }
}

/// The events of one of the two protocols, which have the same names.
macro_rules! data_control {
    ($device:ty, $device_event:ident, $source:ty, $source_event:ident, $offer:ident, $kind:ident) => {
        impl Dispatch<$device, ()> for App {
            fn event(
                app: &mut Self,
                _: &$device,
                event: $device_event::Event,
                (): &(),
                _: &Connection,
                _: &QueueHandle<Self>,
            ) {
                if let $device_event::Event::Selection { id } = event {
                    app.tool.offer = id.map(Offer::$kind);
                }
            }

            event_created_child!(App, $device, [
                $device_event::EVT_DATA_OFFER_OPCODE => ($offer, ()),
            ]);
        }

        impl Dispatch<$source, ()> for App {
            fn event(
                app: &mut Self,
                _: &$source,
                event: $source_event::Event,
                (): &(),
                _: &Connection,
                _: &QueueHandle<Self>,
            ) {
                if let $source_event::Event::Send { fd, .. } = event {
                    let text = app.tool.text.as_bytes();
                    UnixStream::from(fd).write_all(text).expect("a reader");
                }
            }
        }

        delegate_noop!(App: ignore $offer);
    };
}

data_control!(
    ExtDataControlDeviceV1,
    ext_data_control_device_v1,
    ExtDataControlSourceV1,
    ext_data_control_source_v1,
    ExtDataControlOfferV1,
    Ext
);
data_control!(
    ZwlrDataControlDeviceV1,
    zwlr_data_control_device_v1,
    ZwlrDataControlSourceV1,
    zwlr_data_control_source_v1,
    ZwlrDataControlOfferV1,
    Wlr
);
delegate_noop!(App: ExtDataControlManagerV1);
delegate_noop!(App: ZwlrDataControlManagerV1);
