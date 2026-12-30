import Foundation
import Testing

@Test func careLibraryIsBundled() throws {
    let url = try #require(Bundle.main.url(forResource: "care-library", withExtension: "db"))
    let size = try url.resourceValues(forKeys: [.fileSizeKey]).fileSize ?? 0
    #expect(size > 0)
}
