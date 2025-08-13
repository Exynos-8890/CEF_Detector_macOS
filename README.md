# CEF/Electron App Detector

This is a macOS desktop application built with Tauri for detecting browser-based applications installed on your Mac, including Electron, CEF, NWJS, and more.

![alt text](<Screenshot 2025-08-12 at 17.02.21.png>)

## ✨ Features

- 🔍 **Smart Detection**: Automatically scans `/Applications` and `~/Applications` directories
- 📊 **Detailed Statistics**: Shows the number and total size of each framework type
- 📋 **App List**: Lists all detected applications with detailed information
- 💾 **Size Calculation**: Calculates disk space usage of applications and framework files
- 🎨 **Modern UI**: Beautiful user interface built with React + CSS

## 🎯 Supported Framework Types

- **Electron**: Cross-platform desktop app framework based on Chromium and Node.js
- **CEF**: Chromium Embedded Framework
- **NWJS**: Application runtime based on Chromium and Node.js
- **CefSharp**: .NET wrapper for CEF
- **Mini Electron**: Lightweight version of Electron
- **Mini Blink**: Framework based on Blink engine

## 🚀 Quick Start

### Prerequisites

- macOS 10.15+
- Node.js 16+
- Rust 1.60+

### Install Dependencies

```bash
# Install frontend dependencies
npm install

# Install Rust dependencies (automatic)
```

### Development Mode

```bash
# Start development server
npm run tauri dev
```

### Build Application

```bash
# Build production version
npm run tauri build
```

After building, the application will be located in the `src-tauri/target/release/bundle/macos/` directory.

## 🔧 Tech Stack

### Frontend
- **React 18**: User interface framework
- **TypeScript**: Type-safe JavaScript
- **Vite**: Modern frontend build tool
- **CSS3**: Responsive styling

### Backend
- **Rust**: High-performance systems programming language
- **Tauri**: Framework for building lightweight desktop applications
- **walkdir**: Directory traversal library
- **plist**: macOS plist file parsing
- **serde**: Serialization and deserialization

## 📱 Usage Guide

1. **Launch App**: Open the CEF Detector application
2. **Start Scan**: Click the "Start Scan" button
3. **View Results**: 
   - Summary statistics show total number of detected apps and total size
   - Statistics by type show the count and size for each framework
   - Detailed list shows specific information for each app

## 🔍 Detection Principles

The application detects framework types through the following methods:

1. **Framework Directory Detection**: Checks for specific framework files in `Contents/Frameworks/` directory
2. **Resource File Scanning**: Scans for characteristic files in `Contents/Resources/` directory
3. **Info.plist Analysis**: Parses the executable file name in the app's Info.plist file
4. **File Content Matching**: Checks for characteristic strings in key files

## 📊 Output Information

- **App Name**: Name of the .app file (without extension)
- **Framework Type**: Detected framework type (Electron, CEF, etc.)
- **App Size**: Disk usage size of the entire .app bundle
- **Installation Path**: Complete filesystem path of the application
- **Framework File Size**: Size statistics of core framework files

## 🛠 Development Notes

### Project Structure

```
CEF_Detector_macOS/
├── src/                    # React frontend source code
│   ├── App.tsx            # Main app component
│   ├── App.css            # Style file
│   └── main.tsx           # Entry file
├── src-tauri/             # Rust backend source code
│   ├── src/
│   │   ├── lib.rs         # Main business logic
│   │   └── main.rs        # App entry point
│   ├── Cargo.toml         # Rust dependency configuration
│   └── tauri.conf.json    # Tauri app configuration
├── package.json           # Node.js dependency configuration
└── README.md              # Project documentation
```

### Main APIs

- `scan_for_apps()`: Scan applications and return detection results
- `detect_app_type()`: Detect framework type of a single application
- `get_app_size()`: Calculate disk usage size of application
- `get_framework_size()`: Calculate size of framework files

## 🤝 Contributing

1. Fork this project
2. Create feature branch (`git checkout -b feature/AmazingFeature`)
3. Commit changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to branch (`git push origin feature/AmazingFeature`)
5. Open Pull Request

## 📄 License

This project is open source under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🐛 Issue Reporting

If you encounter any issues or have improvement suggestions, please submit them on the [Issues](https://github.com/Exynos-8890/CEF_Detector_macOS/issues) page.

## 📈 Version History

- **v1.0**: Initial version
  - Basic application scanning functionality
  - Support for major framework type detection
  - Responsive user interface
  - Detailed statistics display
