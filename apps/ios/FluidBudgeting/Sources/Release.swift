// Official release identity. scripts/make-signing-keys.sh fills these in once the keys
// exist; they must match docs/verify.md, SECURITY.md, the README and web/src/lib/release.ts.
enum ReleaseInfo {
    static let keyFingerprint = "PENDING-KEY-GENERATION"
    static let repo = "Lin8x/FluidBudgeting"
    static let verifyDocs = "https://github.com/Lin8x/FluidBudgeting/blob/main/docs/verify.md"
}
