Name:           ambalang
Version:        0.1.26
Release:        1%{?dist}
Summary:        Compiler basa Jawa kanthi backend C lan WGSL
License:        MIT
URL:            https://github.com/ambalang/ambalang
Source0:        %{name}-%{version}.tar.gz
BuildArch:      noarch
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
%{_mandir}/man1/ambalang.1

%changelog
* Sun Dec 06 2026 Ambalang Developers <ambalang@localhost> - 0.1.26-1
- Rilis 0.1.26
