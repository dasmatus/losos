import XCTest

final class Pinch: XCTestCase {
  func shot(_ app: XCUIApplication, _ name: String) {
    let held = XCTAttachment(screenshot: app.screenshot())
    held.name = name
    held.lifetime = .keepAlways
    add(held)
    let texts = app.webViews.staticTexts.allElementsBoundByIndex.prefix(6)
    for text in texts { print("PROBE \(name) \(text.label.prefix(30)) \(text.frame)") }
  }
  func testPinch() {
    let app = XCUIApplication(bundleIdentifier: "APP_ID")
    app.launch()
    let web = app.webViews.firstMatch
    XCTAssert(web.waitForExistence(timeout: 90))
    sleep(20)
    for alert in [XCUIApplication(bundleIdentifier: "com.apple.springboard").alerts.firstMatch] where alert.exists { alert.buttons.element(boundBy: 1).tap() }
    sleep(3)
    shot(app, "1-start")
    web.pinch(withScale: 2.5, velocity: 2)
    sleep(2)
    shot(app, "2-pinched")
    web.pinch(withScale: 0.4, velocity: -2)
    sleep(2)
    web.staticTexts.firstMatch.doubleTap()
    sleep(2)
    shot(app, "3-double-tapped")
    let field = web.textFields.firstMatch
    if field.exists { field.tap(); sleep(3); shot(app, "4-field") }
  }
}
