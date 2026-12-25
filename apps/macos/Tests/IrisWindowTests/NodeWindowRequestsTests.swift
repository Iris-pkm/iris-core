import XCTest
@testable import Iris

final class NodeWindowRequestsTests: XCTestCase {
    func testFullScreenRequestIsScopedToTargetAndConsumedOnce() async {
        await MainActor.run {
            let requests = NodeWindowRequests()
            requests.request("notes/a.md", sourceIsFullScreen: true)
            XCTAssertFalse(requests.consume("notes/b.md"))
            XCTAssertTrue(requests.consume("notes/a.md"))
            XCTAssertFalse(requests.consume("notes/a.md"))
            requests.request("notes/a.md", sourceIsFullScreen: true)
            requests.request("notes/a.md", sourceIsFullScreen: false)
            XCTAssertFalse(requests.consume("notes/a.md"))
        }
    }
}
