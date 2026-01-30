## 功能

返回当前windows系统上活跃的应用进程名
内置的工具函数可以获取进程pid，程序路径
{
"process_name":"chrome.exe"
}

## 使用方法

### Windows

cargo build --release

/target/release/nextinspect.exe

### linux

rustup target add x86_64-pc-windows-gnu
sudo apt-get install mingw-w64

cargo build --release --target x86_64-pc-windows-gnu

/target/x86_64-pc-windows-gnu/release/nextinspect.exe
