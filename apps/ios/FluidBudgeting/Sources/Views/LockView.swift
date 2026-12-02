import SwiftUI

/// Everything stays hidden until the vault is unlocked. A decoy passphrase opens a
/// separate, made-up vault that looks exactly like the real one.
struct LockView: View {
    @EnvironmentObject var store: Store
    @State private var pass = ""
    @State private var confirm = ""
    @State private var sample = false
    @State private var error: String?
    @State private var busy = false
    @State private var wait: Int64 = 0
    @FocusState private var focused: Bool

    private var creating: Bool { !store.status.has_vault.bool }

    var body: some View {
        VStack(spacing: 22) {
            Spacer()
            Image("Logo").resizable().frame(width: 84, height: 84).clipShape(RoundedRectangle(cornerRadius: 20))
                .shadow(color: .black.opacity(0.15), radius: 10, y: 4)
            VStack(spacing: 6) {
                Text("FluidBudgeting").font(.largeTitle.bold())
                Text(creating ? "Choose a passphrase. It encrypts everything on this device and can't be recovered." : "Locked")
                    .font(.subheadline).foregroundStyle(.secondary).multilineTextAlignment(.center)
            }
            VStack(spacing: 10) {
                SecureField("Passphrase", text: $pass)
                    .textContentType(creating ? .newPassword : .password)
                    .focused($focused)
                    .submitLabel(.go)
                    .onSubmit(go)
                if creating {
                    SecureField("Confirm passphrase", text: $confirm).textContentType(.newPassword).onSubmit(go)
                    StrengthLabel(pass: pass)
                    Toggle("Start with sample data", isOn: $sample).font(.subheadline)
                }
            }
            .textFieldStyle(.roundedBorder)
            .frame(maxWidth: 360)

            if let error { Text(error).font(.footnote).foregroundStyle(.red).multilineTextAlignment(.center) }
            if wait > 0 { Text("Too many tries. Wait \(wait) s.").font(.footnote).foregroundStyle(.orange) }

            Button(action: go) {
                Text(creating ? "Create vault" : "Unlock").frame(maxWidth: 360).padding(.vertical, 4)
            }
            .buttonStyle(.borderedProminent)
            .disabled(busy || pass.isEmpty || wait > 0)

            if !creating && store.biometricsEnabled {
                Button { Task { await bio() } } label: { Label("Unlock with \(store.biometryName)", systemImage: store.biometryName == "Touch ID" ? "touchid" : "faceid") }
            }
            Spacer()
            Text("No account. No tracking. Your data stays encrypted on your devices.")
                .font(.caption).foregroundStyle(.secondary).multilineTextAlignment(.center)
        }
        .padding(28)
        .onAppear {
            focused = !store.biometricsEnabled
            tick()
            if !creating && store.biometricsEnabled { Task { await bio() } }
        }
    }

    private func tick() {
        wait = (store.status.wait_ms.int + 999) / 1000
        if wait > 0 {
            DispatchQueue.main.asyncAfter(deadline: .now() + 1) { tick() }
        }
    }

    private func go() {
        error = nil
        if creating {
            guard pass.count >= 8 else { error = "Use at least 8 characters."; return }
            guard pass == confirm else { error = "The passphrases don't match."; return }
        }
        busy = true
        // Argon2id is deliberately slow; keep the UI responsive.
        let p = pass
        Task {
            defer { busy = false }
            do {
                if creating { try store.create(pass: p, sample: sample) } else { try store.unlock(pass: p) }
                pass = ""
                confirm = ""
            } catch {
                self.error = describe(error)
                pass = ""
                tick()
            }
        }
    }

    private func bio() async {
        do { try await store.unlockWithBiometrics() } catch { self.error = describe(error) }
    }
}
