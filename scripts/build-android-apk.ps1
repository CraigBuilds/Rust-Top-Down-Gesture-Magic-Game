param(
    [ValidateSet("debug", "release")]
    [string]$NativeProfile = "release",

    [switch]$Clean,
    [switch]$Install
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
$ToolRoot = Join-Path $RepoRoot "target\android-toolchain"
$SdkRoot = Join-Path $ToolRoot "sdk"
$JdkRoot = Join-Path $ToolRoot "jdk-17"
$GradleVersion = "8.10.2"
$GradleRoot = Join-Path $ToolRoot "gradle-$GradleVersion"
$GradleBat = Join-Path $GradleRoot "bin\gradle.bat"
$NdkVersion = "27.2.12479018"

function Write-Step($Message) {
    Write-Host ""
    Write-Host "==> $Message"
}

function Ensure-Directory($Path) {
    if (-not (Test-Path $Path)) {
        New-Item -ItemType Directory -Path $Path | Out-Null
    }
}

function Download-File($Url, $OutFile) {
    if (Test-Path $OutFile) {
        return
    }

    Ensure-Directory (Split-Path $OutFile -Parent)
    Write-Host "Downloading $Url"
    Invoke-WebRequest -UseBasicParsing -Uri $Url -OutFile $OutFile
}

function Expand-Zip($ZipPath, $Destination) {
    Ensure-Directory $Destination

    $Tar = Get-Command tar.exe -ErrorAction SilentlyContinue
    if ($Tar) {
        & $Tar.Source -xf $ZipPath -C $Destination
        if ($LASTEXITCODE -ne 0) {
            throw "tar.exe failed to extract $ZipPath."
        }
        return
    }

    Expand-Archive -Path $ZipPath -DestinationPath $Destination -Force
}

function Install-ZipTool($Name, $Url, $Destination, $ProbeRelativePath) {
    $ProbePath = Join-Path $Destination $ProbeRelativePath
    if (Test-Path $ProbePath) {
        return
    }

    Ensure-Directory $ToolRoot
    $ZipPath = Join-Path $ToolRoot "$Name.zip"
    $ExtractPath = Join-Path $ToolRoot "$Name-extract"

    Download-File $Url $ZipPath

    if (Test-Path $ExtractPath) {
        Remove-Item -Recurse -Force $ExtractPath
    }
    if (Test-Path $Destination) {
        Remove-Item -Recurse -Force $Destination
    }

    Expand-Zip $ZipPath $ExtractPath
    $InstallRoot = Get-ChildItem -Path $ExtractPath -Directory | Select-Object -First 1
    if (-not $InstallRoot) {
        throw "Could not find extracted root directory for $Name."
    }

    Move-Item -Path $InstallRoot.FullName -Destination $Destination
    Remove-Item -Recurse -Force $ExtractPath
}

function Install-AndroidCommandLineTools {
    $SdkManager = Join-Path $SdkRoot "cmdline-tools\latest\bin\sdkmanager.bat"
    if (Test-Path $SdkManager) {
        return
    }

    Ensure-Directory $ToolRoot
    $ZipPath = Join-Path $ToolRoot "android-commandlinetools.zip"
    $ExtractPath = Join-Path $ToolRoot "android-commandlinetools-extract"
    $LatestPath = Join-Path $SdkRoot "cmdline-tools\latest"

    Download-File "https://dl.google.com/android/repository/commandlinetools-win-11076708_latest.zip" $ZipPath

    if (Test-Path $ExtractPath) {
        Remove-Item -Recurse -Force $ExtractPath
    }
    if (Test-Path $LatestPath) {
        Remove-Item -Recurse -Force $LatestPath
    }

    Expand-Zip $ZipPath $ExtractPath
    Ensure-Directory (Split-Path $LatestPath -Parent)
    Move-Item -Path (Join-Path $ExtractPath "cmdline-tools") -Destination $LatestPath
    Remove-Item -Recurse -Force $ExtractPath
}

function Invoke-Checked($Command, $Arguments, $WorkingDirectory = $RepoRoot) {
    Push-Location $WorkingDirectory
    try {
        & $Command @Arguments
        if ($LASTEXITCODE -ne 0) {
            throw "$Command failed with exit code $LASTEXITCODE."
        }
    } finally {
        Pop-Location
    }
}

function Invoke-SdkManagerWithYes($Arguments) {
    $SdkManager = Join-Path $SdkRoot "cmdline-tools\latest\bin\sdkmanager.bat"
    1..200 | ForEach-Object { "y" } | & $SdkManager @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "sdkmanager failed with exit code $LASTEXITCODE."
    }
}

Write-Step "Preparing local Android build tools"
Ensure-Directory $ToolRoot

Install-ZipTool `
    "jdk-17" `
    "https://api.adoptium.net/v3/binary/latest/17/ga/windows/x64/jdk/hotspot/normal/eclipse?project=jdk" `
    $JdkRoot `
    "bin\java.exe"

Install-ZipTool `
    "gradle-$GradleVersion" `
    "https://services.gradle.org/distributions/gradle-$GradleVersion-bin.zip" `
    $GradleRoot `
    "bin\gradle.bat"

Install-AndroidCommandLineTools

$env:JAVA_HOME = $JdkRoot
$env:ANDROID_HOME = $SdkRoot
$env:ANDROID_SDK_ROOT = $SdkRoot
$env:ANDROID_NDK_HOME = Join-Path $SdkRoot "ndk\$NdkVersion"
$env:PATH = "$JdkRoot\bin;$SdkRoot\platform-tools;$env:PATH"

Write-Step "Installing Android SDK packages"
Invoke-SdkManagerWithYes @(
    "--sdk_root=$SdkRoot",
    "--licenses"
)
Invoke-SdkManagerWithYes @(
    "--sdk_root=$SdkRoot",
    "platform-tools",
    "platforms;android-35",
    "build-tools;35.0.0",
    "ndk;$NdkVersion"
)

Write-Step "Writing Android local.properties"
$LocalProperties = Join-Path $RepoRoot "android\local.properties"
$SdkDir = $SdkRoot.Replace("\", "/")
Set-Content -Path $LocalProperties -Value "sdk.dir=$SdkDir`n" -NoNewline

Write-Step "Ensuring Rust Android target and cargo-ndk"
Invoke-Checked "rustup" @("target", "add", "aarch64-linux-android", "x86_64-linux-android")
try {
    Invoke-Checked "cargo" @("ndk", "--version")
} catch {
    Write-Host "cargo-ndk was not found; installing it with cargo."
    Invoke-Checked "cargo" @("install", "cargo-ndk", "--locked")
    Invoke-Checked "cargo" @("ndk", "--version")
}

if ($Clean) {
    Write-Step "Cleaning generated Android outputs"
    $JniLibs = Join-Path $RepoRoot "android\app\src\main\jniLibs"
    $AndroidBuild = Join-Path $RepoRoot "android\app\build"
    $ApkOut = Join-Path $RepoRoot "target\android-apk"

    foreach ($Path in @($JniLibs, $AndroidBuild, $ApkOut)) {
        if (Test-Path $Path) {
            Remove-Item -Recurse -Force $Path
        }
    }
}

Write-Step "Copying Bevy assets into the APK asset tree"
$AndroidAssets = Join-Path $RepoRoot "android\app\src\main\assets"
if (Test-Path $AndroidAssets) {
    Get-ChildItem -Path $AndroidAssets -Force | Remove-Item -Recurse -Force
}
Ensure-Directory $AndroidAssets
Copy-Item -Path (Join-Path $RepoRoot "assets\*") -Destination $AndroidAssets -Recurse -Force

Write-Step "Building Rust native libraries for Android"
$JniOutput = Join-Path $RepoRoot "android\app\src\main\jniLibs"
foreach ($Abi in @("arm64-v8a", "x86_64")) {
    $CargoArgs = @(
        "ndk",
        "-t", $Abi,
        "-P", "31",
        "-o", $JniOutput,
        "build"
    )
    if ($NativeProfile -eq "release") {
        $CargoArgs += "--release"
    }
    Invoke-Checked "cargo" $CargoArgs
}

Write-Step "Assembling debug-signed Android APK"
Invoke-Checked $GradleBat @("--no-daemon", "--no-watch-fs", ":app:assembleDebug") (Join-Path $RepoRoot "android")

$BuiltApk = Join-Path $RepoRoot "android\app\build\outputs\apk\debug\app-debug.apk"
if (-not (Test-Path $BuiltApk)) {
    throw "Gradle finished, but the expected APK was not found at $BuiltApk."
}

[Reflection.Assembly]::LoadWithPartialName("System.IO.Compression.FileSystem") | Out-Null
$ApkZip = [System.IO.Compression.ZipFile]::OpenRead($BuiltApk)
try {
    $EntryNames = $ApkZip.Entries | ForEach-Object { $_.FullName }
    $ExpectedNativeLibs = @(
        "lib/arm64-v8a/librust_top_down_open_world_game.so",
        "lib/x86_64/librust_top_down_open_world_game.so"
    )
    $ExpectedAsset = "assets/blood-splatter.png"

    foreach ($ExpectedNativeLib in $ExpectedNativeLibs) {
        if ($EntryNames -notcontains $ExpectedNativeLib) {
            throw "APK is missing $ExpectedNativeLib."
        }
    }
    if ($EntryNames -notcontains $ExpectedAsset) {
        throw "APK is missing $ExpectedAsset."
    }
} finally {
    $ApkZip.Dispose()
}

$ApkOutputDir = Join-Path $RepoRoot "target\android-apk"
Ensure-Directory $ApkOutputDir
$ApkOutput = Join-Path $ApkOutputDir "rust-top-down-open-world-game-debug.apk"
Copy-Item -Path $BuiltApk -Destination $ApkOutput -Force

Write-Step "APK ready"
Write-Host $ApkOutput

if ($Install) {
    Write-Step "Installing on connected Android device"
    Invoke-Checked "adb" @("install", "-r", $ApkOutput)
}
