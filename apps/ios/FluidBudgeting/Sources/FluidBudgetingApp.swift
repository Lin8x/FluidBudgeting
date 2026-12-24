import BackgroundTasks
import SwiftUI

@main
struct FluidBudgetingApp: App {
    @StateObject private var store = Store()
    @Environment(\.scenePhase) private var phase

    init() {
        Automation.registerBackgroundTask()
    }

    var body: some Scene {
        WindowGroup {
            RootView()
                .environmentObject(store)
                .onOpenURL { store.handle(url: $0) }
        }
        .onChange(of: phase) { _, new in
            store.scenePhaseChanged(new)
        }
    }
}

struct RootView: View {
    @EnvironmentObject var store: Store

    var body: some View {
        ZStack {
            if store.unlocked {
                if store.onboarding {
                    OnboardingView()
                } else {
                    MainView()
                }
            } else {
                LockView()
            }
            // Hide balances in the app switcher and screen recordings.
            if store.shielded {
                PrivacyShield()
            }
        }
        .overlay(alignment: .bottom) {
            if let t = store.toast {
                Text(t).font(.subheadline).padding(.horizontal, 16).padding(.vertical, 10)
                    .background(.regularMaterial, in: Capsule())
                    .padding(.bottom, 70)
                    .transition(.move(edge: .bottom).combined(with: .opacity))
            }
        }
        .tint(.accentColor)
        .animation(.easeInOut(duration: 0.15), value: store.shielded)
        .alert("Unlock with \(store.biometryName)?", isPresented: $store.offerBiometrics) {
            Button("Use \(store.biometryName)") {
                UserDefaults.standard.set(true, forKey: "bioAsked")
                Task { do { try await store.enableBiometrics() } catch { store.show(describe(error)) } }
            }
            Button("Not now", role: .cancel) { UserDefaults.standard.set(true, forKey: "bioAsked") }
        } message: {
            Text("Skip typing your passphrase next time. Your passphrase still works.")
        }
    }
}

struct PrivacyShield: View {
    var body: some View {
        ZStack {
            Rectangle().fill(.ultraThickMaterial).ignoresSafeArea()
            VStack(spacing: 12) {
                Image("Logo").resizable().frame(width: 72, height: 72).clipShape(RoundedRectangle(cornerRadius: 16))
                Text("FluidBudgeting").font(.headline)
            }
        }
        .accessibilityLabel(Text("Content hidden"))
    }
}

/// The shell follows the window (Layout.swift): a bottom tab bar in the phone layout, a side rail
/// on medium and short windows, a full sidebar on wide ones. Every layout reaches every screen;
/// the open section is kept in the store, so it survives a layout change.
struct MainView: View {
    @EnvironmentObject var store: Store

    var body: some View {
        AdaptiveWindow { layout in
            switch layout.nav {
            case .bottom: tabs(layout)
            case .rail, .sidebar: split(layout)
            }
        }
    }

    private var selection: Binding<AppSection?> {
        Binding(get: { store.section }, set: { if let v = $0 { store.section = v } })
    }

    private func tabs(_ layout: WindowLayout) -> some View {
        TabView(selection: $store.section) {
            ForEach(AppSection.tabs) { s in
                NavigationStack {
                    s.view
                        .navigationBarTitleDisplayMode(layout.isShort ? .inline : .automatic)
                        .toolbar { ToolbarItem(placement: .topBarTrailing) { LockButton() } }
                }
                .tabItem { Label(s.title, systemImage: s.icon) }
                .tag(s)
            }
        }
    }

    private func split(_ layout: WindowLayout) -> some View {
        let rail = layout.nav == .rail
        return NavigationSplitView {
            List(AppSection.allCases, selection: selection) { s in
                Group {
                    if rail {
                        // A rail: icons with small labels, or icons alone when the window is short.
                        VStack(spacing: 3) {
                            TileLabel(s.title, symbol: s.icon, color: s.color).labelStyle(.iconOnly)
                            if !layout.isShort { Text(s.title).font(.caption2).lineLimit(1).minimumScaleFactor(0.7) }
                        }
                        .frame(maxWidth: .infinity)
                        .accessibilityElement(children: .ignore)
                        .accessibilityLabel(Text(s.title))
                    } else {
                        TileLabel(s.title, symbol: s.icon, color: s.color)
                    }
                }
                .tag(s)
            }
            .navigationTitle(rail ? "" : "FluidBudgeting")
            .toolbar { ToolbarItem(placement: .topBarTrailing) { LockButton() } }
            .navigationSplitViewColumnWidth(rail ? 88 : 240)
        } detail: {
            NavigationStack {
                store.section.view
                    .navigationBarTitleDisplayMode(layout.isShort ? .inline : .automatic)
                    // Very wide windows keep content at a readable width instead of stretching.
                    .frame(maxWidth: layout.arrangement == .verywide ? 1760 : .infinity)
                    .frame(maxWidth: .infinity)
            }
        }
        .navigationSplitViewStyle(.balanced)
    }
}

struct LockButton: View {
    @EnvironmentObject var store: Store
    var body: some View {
        Button { store.lock() } label: { Image(systemName: "lock.fill") }
            .accessibilityLabel(Text("Lock now"))
    }
}

enum AppSection: String, CaseIterable, Identifiable, Hashable {
    case overview, insights, goals, spending, transactions, budgets, accounts, investments, portfolio, forecast, economy, moving, transfers, apps, settings
    var id: String { rawValue }

    /// The phone tab bar holds five; the rest live under More.
    static let tabs: [AppSection] = [.overview, .transactions, .budgets, .accounts, .more]

    static var more: AppSection { .settings }

    var title: String {
        switch self {
        case .overview: "Home"
        case .insights: "Insights"
        case .spending: "Spending"
        case .transactions: "Transactions"
        case .budgets: "Budgets"
        case .accounts: "Accounts"
        case .investments: "Investments"
        case .portfolio: "Portfolio plan"
        case .forecast: "Forecast"
        case .goals: "Goals"
        case .economy: "Economy"
        case .moving: "Moving"
        case .transfers: "Automate your split"
        case .apps: "Bank apps"
        case .settings: "More"
        }
    }

    /// Same colors as the web app's sections.
    var color: TileColor {
        switch self {
        case .overview: .blue
        case .spending, .transactions: .orange
        case .budgets, .goals, .transfers: .red
        case .accounts, .investments, .portfolio, .forecast, .apps: .teal
        case .insights, .economy, .moving: .purple
        case .settings: .gray
        }
    }

    var icon: String {
        switch self {
        case .overview: "house"
        case .insights: "sparkle.magnifyingglass"
        case .spending: "chart.bar"
        case .transactions: "list.bullet.rectangle"
        case .budgets: "gauge.with.dots.needle.33percent"
        case .accounts: "building.columns"
        case .investments: "chart.line.uptrend.xyaxis"
        case .portfolio: "chart.pie"
        case .forecast: "sparkles"
        case .goals: "flag"
        case .economy: "globe.americas"
        case .moving: "box.truck"
        case .transfers: "arrow.triangle.branch"
        case .apps: "arrow.up.forward.app"
        case .settings: "ellipsis.circle"
        }
    }

    @ViewBuilder var view: some View {
        switch self {
        case .overview: OverviewView()
        case .insights: InsightsView()
        case .spending: SpendingView()
        case .transactions: TransactionsView()
        case .budgets: BudgetsView()
        case .accounts: AccountsView()
        case .investments: InvestmentsView()
        case .portfolio: PortfolioView()
        case .forecast: ForecastView()
        case .goals: GoalsView()
        case .economy: EconomyView()
        case .moving: MovingView()
        case .transfers: TransfersView()
        case .apps: LinkedAppsView()
        case .settings: MoreView()
        }
    }
}
