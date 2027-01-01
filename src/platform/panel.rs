use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_foundation::{NSDate, NSDefaultRunLoopMode, NSPoint, NSRect, NSSize, NSString};

fn rect(x: f64, y: f64, width: f64, height: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(width, height))
}

fn label(mtm: MainThreadMarker, frame: NSRect) -> objc2::rc::Retained<NSTextField> {
    let field = NSTextField::labelWithString(&NSString::from_str(""), mtm);
    field.setFrame(frame);
    field.setFont(Some(&NSFont::monospacedSystemFontOfSize_weight(14., 0.3)));
    field.setTextColor(Some(&NSColor::whiteColor()));
    field.setAlignment(NSTextAlignment::Center);
    field
}

pub fn show() -> Option<Retained<NSPanel>> {
    let mtm = MainThreadMarker::new()?;
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    if !app.isRunning() {
        app.finishLaunching();
    }
    let screen = NSScreen::mainScreen(mtm)?.visibleFrame();
    let frame = rect(
        screen.origin.x + (screen.size.width - 236.) / 2.,
        screen.origin.y + 44.,
        236.,
        46.,
    );
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm),
        frame,
        NSWindowStyleMask::NonactivatingPanel,
        NSBackingStoreType::Buffered,
        false,
    );
    panel.setLevel(NSFloatingWindowLevel);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    panel.setIgnoresMouseEvents(true);
    panel.setHidesOnDeactivate(false);
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(true);
    let view = panel.contentView()?;
    view.setWantsLayer(true);
    let layer = view.layer()?;
    layer.setCornerRadius(23.);
    layer.setBackgroundColor(Some(
        &NSColor::colorWithSRGBRed_green_blue_alpha(0.09, 0.1, 0.12, 0.96).CGColor(),
    ));
    let icon = label(mtm, rect(14., 13., 26., 20.));
    icon.setTextColor(Some(&NSColor::systemMintColor()));
    icon.setStringValue(&NSString::from_str("▶"));
    let text = label(mtm, rect(40., 13., 180., 20.));
    text.setStringValue(&NSString::from_str("Playing audio"));
    view.addSubview(&icon);
    view.addSubview(&text);
    panel.orderFrontRegardless();
    Some(panel)
}

pub fn pump() {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let app = NSApplication::sharedApplication(mtm);
    objc2::rc::autoreleasepool(|_| {
        while let Some(event) = app.nextEventMatchingMask_untilDate_inMode_dequeue(
            NSEventMask::Any,
            Some(&NSDate::distantPast()),
            unsafe { NSDefaultRunLoopMode },
            true,
        ) {
            app.sendEvent(&event);
        }
        app.updateWindows();
    });
}
