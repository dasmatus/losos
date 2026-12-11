# Pester 5: Invoke-Pester tools/bfs.Tests.ps1
BeforeAll {
  . "$PSScriptRoot/bfs.ps1"
}

Describe 'ConvertTo-BfsEdge' {
  It 'takes true and false' {
    ConvertTo-BfsEdge 'true' | Should -BeTrue
    ConvertTo-BfsEdge 'false' | Should -BeFalse
  }
  It 'refuses anything else, naming it' {
    foreach ($bad in 'yes', 'TRUE', '1', '', 'maybe') {
      { ConvertTo-BfsEdge $bad } | Should -Throw "*'$bad' is not a boolean*true or false*"
    }
  }
  It 'defaults to true' {
    $ast = [System.Management.Automation.Language.Parser]::ParseFile("$PSScriptRoot/bfs.ps1", [ref]$null, [ref]$null)
    $edge = $ast.ParamBlock.Parameters | Where-Object { $_.Name.VariablePath.UserPath -eq 'Edge' }
    $edge.DefaultValue.Value | Should -Be 'true'
  }
}

Describe 'Get-BfsAttr' {
  It 'picks the installer' {
    Get-BfsAttr $true | Should -Be 'nixosConfigurations.iso.config.system.build.isoImage'
    Get-BfsAttr $false | Should -Be 'nixosConfigurations.iso-edgeless.config.system.build.isoImage'
  }
}

Describe 'Select-BfsRoute' {
  It 'prefers WSL' { Select-BfsRoute $true 'docker' $false | Should -Be 'wsl' }
  It 'uses a container without WSL' { Select-BfsRoute $false 'podman' $false | Should -Be 'container' }
  It 'uses a container when WSL is refused' { Select-BfsRoute $true 'docker' $true | Should -Be 'container' }
  It 'has nowhere to go with neither' { Select-BfsRoute $false $null $false | Should -Be 'none' }
}

Describe 'ConvertTo-BfsWslPath' {
  It 'maps a drive path' {
    ConvertTo-BfsWslPath 'C:\Users\me\Downloads' | Should -Be '/mnt/c/Users/me/Downloads'
    ConvertTo-BfsWslPath 'D:/isos/' | Should -Be '/mnt/d/isos'
  }
  It 'refuses a share' { { ConvertTo-BfsWslPath '\\server\share' } | Should -Throw }
}

Describe 'Test-BfsOnWindows' {
  It 'is true when PSEdition is Desktop' {
    Test-BfsOnWindows -Edition Desktop -IsWindows $false -OS '' | Should -BeTrue
  }
  It 'is true when $IsWindows says so' {
    Test-BfsOnWindows -Edition Core -IsWindows $true -OS '' | Should -BeTrue
  }
  It 'is true when the OS is Windows_NT' {
    Test-BfsOnWindows -Edition Core -IsWindows $false -OS 'Windows_NT' | Should -BeTrue
  }
  It 'is false on other platforms' {
    Test-BfsOnWindows -Edition Core -IsWindows $false -OS 'Unix' | Should -BeFalse
  }
}

Describe 'Get-BfsWslScript' {
  It 'builds the target and copies to the Windows folder' {
    $s = Get-BfsWslScript 'github:dasmatus/losos#x' '/mnt/c/Users/me/Downloads' $false
    $s | Should -BeLike "*build 'github:dasmatus/losos#x'*"
    $s | Should -BeLike "*cp `"`$f`" '/mnt/c/Users/me/Downloads/'*"
    $s | Should -Not -BeLike '*nixos.org/nix/install*'
  }
  It 'installs Nix only when asked' {
    Get-BfsWslScript 't' '/mnt/c/x' $true | Should -BeLike '*nixos.org/nix/install*--no-daemon*'
  }
}

Describe 'Get-BfsContainerArgs' {
  It 'runs the pinned image with the store volume' {
    $a = Get-BfsContainerArgs 'github:dasmatus/losos#y' 'C:\isos'
    $a[0..1] | Should -Be @('run', '--rm')
    $a | Should -Contain 'losos-bfs-nix:/nix'
    $a | Should -Contain 'C:\isos:/out'
    ($a | Where-Object { $_ -like 'docker.io/nixos/nix:2.35.6@sha256:*' }) | Should -Not -BeNullOrEmpty
    $i = $a.IndexOf('-c')
    $a[$i - 1] | Should -Be 'sh'
    $a[$i + 1] | Should -BeLike '*sh /tmp/bfs.sh github:dasmatus/losos#y'
    # PR side asserted the target as the last argument; under #1277 it is the
    # last word of that shell line instead of a separate argument.
    $a[-1] | Should -BeLike '*github:dasmatus/losos#y'
  }
  It 'puts no quotes on any native command line argument' {
    $a = Get-BfsContainerArgs 'github:dasmatus/losos#y' 'C:\isos'
    foreach ($e in $a) {
      $e | Should -Not -Match '"'
      $e | Should -Not -Match "'"
    }
  }
}

Describe 'ConvertTo-BfsPayload' {
  It 'is base64 of the UTF-8 bytes, with no line breaks' {
    ConvertTo-BfsPayload 'a' | Should -BeExactly 'YQ=='
    ConvertTo-BfsPayload "quote's ok" | Should -Not -Match '\s'
    [System.Text.Encoding]::UTF8.GetString(
      [Convert]::FromBase64String((ConvertTo-BfsPayload "quote's ok"))) | Should -BeExactly "quote's ok"
  }
}

Describe 'Get-BfsShellLine' {
  It 'returns a single quote-free argument' {
    $line = Get-BfsShellLine 'echo hi' @('x#y')
    $line | Should -Not -Match '"'
    $line | Should -Not -Match "'"
    $line | Should -Match '^echo \S+ \| base64 -d > /tmp/bfs\.sh && sh /tmp/bfs\.sh x#y$'
  }
  It 'round trips the original script exactly' {
    $scripts = @(
      $BfsContainerScript,
      (Get-BfsWslScript 'github:dasmatus/losos#x' '/mnt/c/Users/me/Downloads' $true)
    )
    foreach ($script in $scripts) {
      $line = Get-BfsShellLine $script @()
      $m = [regex]::Match($line, '^echo (\S+) \| base64 -d > /tmp/bfs\.sh && sh /tmp/bfs\.sh$')
      $m.Success | Should -BeTrue
      $m.Groups[1].Value | Should -Not -Match '\s'
      $roundTrip = [System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($m.Groups[1].Value))
      $roundTrip | Should -BeExactly $script
    }
  }
  It 'throws for an argument containing a space or a quote' {
    foreach ($bad in 'has space', "has'quote", 'has"quote', "has`tquote", "has`nquote") {
      { Get-BfsShellLine 'echo hi' @($bad) } | Should -Throw
    }
    { Get-BfsShellLine 'echo hi' @('ok', 'not ok') } | Should -Throw
    { Get-BfsShellLine 'echo hi' @("ok", "it's") } | Should -Throw
    { Get-BfsShellLine 'echo hi' @('ok', 'say "hi"') } | Should -Throw
  }
}

Describe 'bfs.ps1 entry' {
  It 'refuses a non-boolean -Edge with exit 2' {
    $out = & pwsh -NoProfile -File "$PSScriptRoot/bfs.ps1" -Edge maybe 2>&1 | Out-String
    $LASTEXITCODE | Should -Be 2
    $out | Should -BeLike "*'maybe' is not a boolean*"
  }
}
