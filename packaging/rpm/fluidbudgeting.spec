# COPR (Fedora) and OBS (openSUSE) spec. Repackages the official release tarball.
Name:           fluidbudgeting
Version:        @VERSION@
Release:        1%{?dist}
Summary:        Private, automatic budgeting
License:        Apache-2.0
URL:            https://github.com/Lin8x/FluidBudgeting
Packager:       Lin8x <lin8x.github@gmail.com>
Source0:        https://github.com/Lin8x/FluidBudgeting/releases/download/v%{version}/FluidBudgeting-linux-%{_arch}.tar.gz
ExclusiveArch:  x86_64 aarch64
%if 0%{?suse_version}
Requires:       libwebkit2gtk-4_1-0
%else
Requires:       webkit2gtk4.1
%endif
%global debug_package %{nil}

%description
Track spending, budgets, investments and net worth. Banks sync on their own through SimpleFIN,
prices update automatically, and everything is encrypted on your device.

%prep
%setup -q -n FluidBudgeting

%install
install -Dm755 fluidbudgeting %{buildroot}%{_bindir}/fluidbudgeting
install -Dm644 io.github.lin8x.fluidbudgeting.desktop %{buildroot}%{_datadir}/applications/io.github.lin8x.fluidbudgeting.desktop
install -Dm644 io.github.lin8x.fluidbudgeting.metainfo.xml %{buildroot}%{_datadir}/metainfo/io.github.lin8x.fluidbudgeting.metainfo.xml
install -Dm644 icon.png %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/io.github.lin8x.fluidbudgeting.png

%files
%license LICENSE
%{_bindir}/fluidbudgeting
%{_datadir}/applications/io.github.lin8x.fluidbudgeting.desktop
%{_datadir}/metainfo/io.github.lin8x.fluidbudgeting.metainfo.xml
%{_datadir}/icons/hicolor/256x256/apps/io.github.lin8x.fluidbudgeting.png

%changelog
* @RPMDATE@ Lin8x <lin8x.github@gmail.com> - @VERSION@-1
- See https://github.com/Lin8x/FluidBudgeting/releases/tag/v@VERSION@
