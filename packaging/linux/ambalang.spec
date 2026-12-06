Name:           ambalang
Version:        0.1.27
Release:        1%{?dist}
Summary:        Compiler basa Jawa kanthi backend C lan WGSL
License:        MIT
URL:            https://github.com/dextryayers/ambalang
Source0:        %{name}-%{version}.tar.gz
# Binary saka cargo wis distrip; ora ana debuginfo kapisah.
%global debug_package %{nil}
Requires:       glibc
Recommends:     gcc
Recommends:     python3

%description
Ambalang is a Javanesque programming language with static type inference,
borrow-checked memory safety, and C and WGSL backends. The compiler lowers
programs to self-contained C and compiles them with the system C compiler.

%prep
%setup -q

%install
install -Dm755 ambalang %{buildroot}%{_bindir}/ambalang
install -Dm644 ambalang.1 %{buildroot}%{_mandir}/man1/ambalang.1

%files
%{_bindir}/ambalang
%{_mandir}/man1/ambalang.1*

%changelog
* Mon Dec 07 2026 Ambalang Developers <ytaniipid@gmail.com> - 0.1.27-1
- Rilis 0.1.27: portabilitas runtime Windows/macOS, paket lintas platform
- Instalasi: deb, rpm, tar.gz, AppImage, exe, msi, dmg, pkg
