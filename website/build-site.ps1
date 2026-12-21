param(
  [string]$SiteUrl = 'https://simonfas.github.io/windows-lite-apps/',
  [string]$SitePath = '/windows-lite-apps/',
  [switch]$SkipOg
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$root = $PSScriptRoot
$today = Get-Date -Format 'yyyy-MM-dd'
$utf8 = New-Object System.Text.UTF8Encoding($false)
$data = Get-Content -Raw -Encoding UTF8 (Join-Path $root 'data\site.json') | ConvertFrom-Json
$repo = 'https://github.com/Simonfas/windows-lite-apps'
$pages = New-Object System.Collections.ArrayList
$sizeCache = @{}
$written = New-Object System.Collections.ArrayList

function Enc([string]$s) { [System.Net.WebUtility]::HtmlEncode($s) }

function Put([string]$rel, [string]$text) {
  $path = Join-Path $root ($rel -replace '/', '\')
  $dir = Split-Path $path -Parent
  if (-not (Test-Path $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
  [IO.File]::WriteAllText($path, $text, $utf8)
  [void]$written.Add($rel)
}

function Base([string]$lang) { if ($lang -eq 'da') { 'da/' } else { '' } }
function Canon([string]$rel) { $SiteUrl + ($rel -replace 'index\.html$', '') }
function Alt([string]$lang, [string]$rel) { if ($lang -eq 'da') { $rel.Substring(3) } else { 'da/' + $rel } }
function Ui([string]$lang, [string]$key) { $data.ui.$lang.$key }

function ImgSize([string]$file) {
  if (-not $sizeCache.ContainsKey($file)) {
    $img = [System.Drawing.Image]::FromFile($file)
    $sizeCache[$file] = @($img.Width, $img.Height)
    $img.Dispose()
  }
  return $sizeCache[$file]
}

function NavLinks([string]$lang) {
  $b = Base $lang
  $items = @(
    @{ k = 'home'; h = $SitePath + $b },
    @{ k = 'apps'; h = $SitePath + $b + 'apps/' },
    @{ k = 'guides'; h = $SitePath + $b + 'guides/' },
    @{ k = 'changelog'; h = $SitePath + $b + 'changelog/' },
    @{ k = 'downloads'; h = $SitePath + $b + 'downloads/' },
    @{ k = 'github'; h = $repo }
  )
  return $items | ForEach-Object { '<a href="' + $_.h + '">' + (Enc (Ui $lang $_.k)) + '</a>' }
}

function NavHtml([string]$lang, [string]$switch) {
  $links = (NavLinks $lang) -join "`n    "
  $label = Enc (Ui $lang 'menu')
  $switchLang = 'da'
  if ($lang -eq 'da') { $switchLang = 'en' }
  $tools = '<button type="button" class="tool-button" data-theme-toggle>' + (Enc (Ui $lang 'theme')) + '</button>' +
    '<a class="tool-button" href="' + $switch + '" hreflang="' + $switchLang + '" lang="' + $switchLang + '">' + (Enc (Ui $lang 'switchLang')) + '</a>'
  return '<nav class="site-nav" aria-label="' + $label + '">' + "`n    " + $links + "`n  </nav>`n  " +
    '<details class="menu-mobile"><summary>' + $label + '</summary><nav class="menu-links" aria-label="' + $label + '">' +
    "`n    " + $links + "`n    " + '<div class="menu-tools">' + $tools + '</div>' + "`n  </nav></details>"
}

function Crumbs([string]$lang, $items) {
  $li = @()
  foreach ($it in $items) {
    if ($it.h) { $li += '<li><a href="' + $it.h + '">' + (Enc $it.l) + '</a></li>' }
    else { $li += '<li aria-current="page">' + (Enc $it.l) + '</li>' }
  }
  return '<nav class="crumbs" aria-label="' + (Enc (Ui $lang 'breadcrumb')) + '"><ol>' + ($li -join '') + '</ol></nav>'
}

function BreadLd($items) {
  $list = @()
  $i = 1
  foreach ($it in $items) {
    $list += @{ '@type' = 'ListItem'; position = $i; name = $it.l; item = $it.u }
    $i++
  }
  return @{ '@type' = 'BreadcrumbList'; itemListElement = $list }
}

function Page([string]$lang, [string]$rel, [string]$title, [string]$desc, [string]$body, $ld, [string]$og, [string]$ogAlt, [bool]$hasAlt, [bool]$sitemap) {
  $base = Base $lang
  $canon = Canon $rel
  $altRel = $null
  if ($hasAlt) { $altRel = Alt $lang $rel }
  $switch = $SitePath + 'da/'
  if ($lang -eq 'da') { $switch = $SitePath }
  if ($altRel) { $switch = $SitePath + ($altRel -replace 'index\.html$', '') }
  $switchLang = 'da'
  if ($lang -eq 'da') { $switchLang = 'en' }
  $hreflang = ''
  if ($altRel) {
    $enRel = $rel; $daRel = $altRel
    if ($lang -eq 'da') { $enRel = $altRel; $daRel = $rel }
    $hreflang = '<link rel="alternate" hreflang="en" href="' + (Canon $enRel) + '">' + "`n  " +
      '<link rel="alternate" hreflang="da" href="' + (Canon $daRel) + '">' + "`n  " +
      '<link rel="alternate" hreflang="x-default" href="' + (Canon $enRel) + '">'
  }
  $ldHtml = ''
  if ($ld) { $ldHtml = '<script type="application/ld+json">' + (ConvertTo-Json $ld -Depth 12 -Compress) + '</script>' }
  $feed = $SitePath + $base + 'feed.xml'
  $ogUrl = $SiteUrl + $og
  $t = Enc $title
  $d = Enc $desc
  $oa = Enc $ogAlt
  $locale = 'en_US'
  $altLocale = 'da_DK'
  if ($lang -eq 'da') { $locale = 'da_DK'; $altLocale = 'en_US' }
  $robots = 'noindex, follow'
  if ($sitemap) { $robots = 'index, follow, max-image-preview:large' }
  $head = @"
<!DOCTYPE html>
<html lang="$lang" data-theme="light">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>$t</title>
  <meta name="description" content="$d">
  <meta name="robots" content="$robots">
  <meta name="author" content="Simonfas">
  <meta name="theme-color" content="#0f6cbd">
  <link rel="canonical" href="$canon">
  $hreflang
  <meta property="og:type" content="website">
  <meta property="og:site_name" content="Windows Lite Apps">
  <meta property="og:title" content="$t">
  <meta property="og:description" content="$d">
  <meta property="og:url" content="$canon">
  <meta property="og:image" content="$ogUrl">
  <meta property="og:image:width" content="1200">
  <meta property="og:image:height" content="630">
  <meta property="og:image:alt" content="$oa">
  <meta property="og:locale" content="$locale">
  <meta property="og:locale:alternate" content="$altLocale">
  <meta name="twitter:card" content="summary_large_image">
  <meta name="twitter:title" content="$t">
  <meta name="twitter:description" content="$d">
  <meta name="twitter:image" content="$ogUrl">
  <link rel="icon" href="$($SitePath)assets/favicon.svg" type="image/svg+xml">
  <link rel="manifest" href="$($SitePath)site.webmanifest">
  <link rel="stylesheet" href="$($SitePath)styles.css">
  <link rel="alternate" type="application/atom+xml" title="Windows Lite Apps" href="$feed">
  $ldHtml
</head>
<body>
"@
  $header = @"
<a class="skip-link" href="#main">$(Enc (Ui $lang 'skip'))</a>
<header class="site-header">
  <a class="brand" href="$SitePath$base" aria-label="Windows Lite Apps">
    <span class="brand-mark" aria-hidden="true">W</span>
    <span>Windows Lite Apps</span>
  </a>
  $(NavHtml $lang $switch)
  <div class="header-tools">
    <button type="button" class="tool-button" data-theme-toggle>$(Enc (Ui $lang 'theme'))</button>
    <a class="tool-button" href="$switch" hreflang="$switchLang" lang="$switchLang">$(Enc (Ui $lang 'switchLang'))</a>
  </div>
</header>
"@
  $footer = @"
<footer class="site-footer">
  <p>$(Enc (Ui $lang 'footerText'))</p>
  <p><a href="$repo">$(Enc (Ui $lang 'sourceCode'))</a> | <a href="$repo/blob/main/LICENSE">MIT License</a> | <a href="$repo/issues">$(Enc (Ui $lang 'reportIssue'))</a> | <a href="$switch" hreflang="$switchLang" lang="$switchLang">$(Enc (Ui $lang 'switchLang'))</a></p>
  <p><a href="https://simonfas.dk">Simonfas.dk</a></p>
  <p><small>$(Enc (Ui $lang 'lastUpdated')) $today</small></p>
</footer>
<script src="$($SitePath)script.js"></script>
</body>
</html>
"@
  $html = $head + "`n" + $header + "`n" + '<main id="main">' + "`n" + $body + "`n" + '</main>' + "`n" + $footer
  if ($sitemap) { [void]$pages.Add(@{ rel = $rel; lang = $lang; alt = $altRel }) }
  Put $rel $html
}

function MakeOg($app, [string]$lang) {
  $name = $app.name.$lang
  $sum = $app.summary.$lang
  $out = Join-Path $root ('assets\og\' + $app.id + '-' + $lang + '.png')
  $dir = Split-Path $out -Parent
  if (-not (Test-Path $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
  $bmp = New-Object System.Drawing.Bitmap 1200, 630
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
  $g.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
  $rect = New-Object System.Drawing.Rectangle 0, 0, 1200, 630
  $grad = New-Object System.Drawing.Drawing2D.LinearGradientBrush $rect, ([System.Drawing.Color]::FromArgb(255, 14, 22, 34)), ([System.Drawing.Color]::FromArgb(255, 15, 80, 140)), 35
  $g.FillRectangle($grad, $rect)
  $white = [System.Drawing.Brushes]::White
  $fb = New-Object System.Drawing.Font 'Segoe UI', 30, ([System.Drawing.FontStyle]::Bold), ([System.Drawing.GraphicsUnit]::Pixel)
  $g.DrawString('Windows Lite Apps', $fb, $white, 70, 60)
  $ft = New-Object System.Drawing.Font 'Segoe UI', 66, ([System.Drawing.FontStyle]::Bold), ([System.Drawing.GraphicsUnit]::Pixel)
  $g.DrawString($name, $ft, $white, (New-Object System.Drawing.RectangleF 70, 160, 500, 200))
  $fs = New-Object System.Drawing.Font 'Segoe UI', 26, ([System.Drawing.FontStyle]::Regular), ([System.Drawing.GraphicsUnit]::Pixel)
  $sb = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 200, 220, 240))
  $g.DrawString($sum, $fs, $sb, (New-Object System.Drawing.RectangleF 70, 390, 480, 170))
  $shot = [System.Drawing.Image]::FromFile((Join-Path $root ('assets\screenshots\' + $app.shot)))
  $scale = [Math]::Min(560 / $shot.Width, 430 / $shot.Height)
  $w = [int]($shot.Width * $scale)
  $h = [int]($shot.Height * $scale)
  $x = 1200 - $w - 60
  $y = [int](315 - $h / 2)
  $g.DrawImage($shot, $x, $y, $w, $h)
  $pen = New-Object System.Drawing.Pen ([System.Drawing.Color]::FromArgb(255, 60, 80, 105)), 2
  $g.DrawRectangle($pen, $x, $y, $w, $h)
  $bmp.Save($out, [System.Drawing.Imaging.ImageFormat]::Png)
  $shot.Dispose(); $g.Dispose(); $bmp.Dispose()
}

function AppScreenshot([string]$file, [string]$altText, [string]$lang, [string]$loading) {
  $url = $SitePath + 'assets/screenshots/' + $file
  $size = ImgSize (Join-Path $root ('assets\screenshots\' + $file))
  '<figure class="app-shot"><img src="' + $url + '" width="' + $size[0] + '" height="' + $size[1] + '" ' + $loading + ' alt="' + (Enc $altText) + '">' +
    '<figcaption><a href="' + $url + '">' + (Enc (Ui $lang 'openScreenshot')) + '</a></figcaption></figure>'
}

function AppPage($app, [string]$lang) {
  $b = Base $lang
  $name = $app.name.$lang
  $sum = $app.summary.$lang
  $rel = $b + 'apps/' + $app.id + '/index.html'
  $canon = Canon $rel
  $crumbs = @(
    @{ l = (Ui $lang 'home'); h = $SitePath + $b; u = $SiteUrl + $b },
    @{ l = (Ui $lang 'apps'); h = $SitePath + $b + 'apps/'; u = $SiteUrl + $b + 'apps/' },
    @{ l = $name; h = $null; u = $canon }
  )
  $feats = ($app.features.$lang | ForEach-Object { '<li>' + (Enc $_) + '</li>' }) -join "`n      "
  $variantHtml = ''
  if ($app.variant) {
    $vl = $app.variant.label.$lang
    $variantHtml = '<h2>' + (Enc $vl) + '</h2>' + "`n    " +
      (AppScreenshot $app.variant.shot $vl $lang 'loading="lazy"') + "`n    " +
      '<p>' + (Enc $app.variant.note.$lang) + '</p>'
  }
  $body = (Crumbs $lang $crumbs) + "`n" +
    '<article class="app-page">' + "`n    " +
    '<h1>' + (Enc $name) + '</h1>' + "`n    " +
    '<p class="lead">' + (Enc $sum) + '</p>' + "`n    " +
    '<p class="fine-print">' + (Enc (Ui $lang 'version')) + ' ' + (Enc $app.version) + ' | ' + (Enc (Ui $lang 'platforms')) + ' | ' + (Enc $app.edition.$lang) + '</p>' + "`n    " +
    '<p class="hero-actions"><a class="button primary" href="' + $SitePath + $b + 'downloads/">' + (Enc (Ui $lang 'getInstallers')) + '</a> <a class="button" href="' + $SitePath + $b + 'apps/">' + (Enc (Ui $lang 'allApps')) + '</a></p>' + "`n    " +
    (AppScreenshot $app.shot $name $lang 'fetchpriority="high"') + "`n    " +
    '<h2>' + (Enc (Ui $lang 'features')) + '</h2>' + "`n    " +
    '<ul class="check-list">' + "`n      " + $feats + "`n    </ul>" + "`n    " +
    $variantHtml + "`n" +
    '</article>'
  $ogRel = 'assets/og/' + $app.id + '-' + $lang + '.png'
  $ld = @{
    '@context' = 'https://schema.org'
    '@graph' = @(
      @{
        '@type' = 'SoftwareApplication'
        '@id' = $canon + '#app'
        name = $name
        description = $sum
        url = $canon
        operatingSystem = 'Windows 10, Windows 11'
        applicationCategory = 'UtilityApplication'
        softwareVersion = $app.version
        offers = @{ '@type' = 'Offer'; price = '0'; priceCurrency = 'USD' }
        author = @{ '@type' = 'Person'; name = 'Simonfas'; url = 'https://simonfas.dk'; sameAs = 'https://github.com/Simonfas' }
        isAccessibleForFree = $true
        license = 'https://opensource.org/licenses/MIT'
        inLanguage = $lang
        image = $SiteUrl + $ogRel
        codeRepository = $repo
        programmingLanguage = 'Rust'
      },
      (BreadLd $crumbs)
    )
  }
  Page $lang $rel ($name + ' - Windows Lite Apps') $sum $body $ld $ogRel $name $true $true
}

function AppsIndex([string]$lang) {
  $b = Base $lang
  $cards = foreach ($app in $data.apps) {
    $sz = ImgSize (Join-Path $root ('assets\screenshots\' + $app.shot))
    $shotClass = 'shot'
    if ($sz[0] -lt $sz[1]) { $shotClass += ' shot-portrait' }
    '<article class="card"><img class="' + $shotClass + '" src="' + $SitePath + 'assets/screenshots/' + $app.shot + '" width="' + $sz[0] + '" height="' + $sz[1] + '" loading="lazy" alt="' + (Enc $app.name.$lang) + '">' +
      '<h3><a href="' + $SitePath + $b + 'apps/' + $app.id + '/">' + (Enc $app.name.$lang) + '</a></h3>' +
      '<p>' + (Enc $app.summary.$lang) + '</p><span class="tag">' + (Enc $app.edition.$lang) + '</span></article>'
  }
  $crumbs = @(
    @{ l = (Ui $lang 'home'); h = $SitePath + $b; u = $SiteUrl + $b },
    @{ l = (Ui $lang 'apps'); h = $null; u = $SiteUrl + $b + 'apps/' }
  )
  $body = (Crumbs $lang $crumbs) + "`n" +
    '<section class="section"><div class="section-head"><h1>' + (Enc (Ui $lang 'appsTitle')) + '</h1><p>' + (Enc (Ui $lang 'appsLead')) + '</p></div>' +
    '<div class="grid">' + ($cards -join "`n") + '</div></section>'
  $ld = @{ '@context' = 'https://schema.org'; '@graph' = @(BreadLd $crumbs) }
  Page $lang ($b + 'apps/index.html') ((Ui $lang 'appsTitle') + ' - Windows Lite Apps') (Ui $lang 'appsLead') $body $ld 'assets/og-image.png' (Ui $lang 'appsTitle') $true $true
}

function GuidePage($guide, [string]$lang) {
  $b = Base $lang
  $title = $guide.title.$lang
  $rel = $b + 'guides/' + $guide.id + '/index.html'
  $crumbs = @(
    @{ l = (Ui $lang 'home'); h = $SitePath + $b; u = $SiteUrl + $b },
    @{ l = (Ui $lang 'guides'); h = $SitePath + $b + 'guides/'; u = $SiteUrl + $b + 'guides/' },
    @{ l = $title; h = $null; u = (Canon $rel) }
  )
  $steps = ($guide.steps.$lang | ForEach-Object { '<li><span>' + (Enc $_) + '</span></li>' }) -join "`n    "
  $notes = ($guide.notes.$lang | ForEach-Object { '<li>' + (Enc $_) + '</li>' }) -join "`n    "
  $downloadsLink = '<p class="hero-actions"><a class="button primary" href="' + $SitePath + $b + 'downloads/">' + (Enc (Ui $lang 'getInstallers')) + '</a></p>'
  $body = (Crumbs $lang $crumbs) + "`n" +
    '<article class="guide"><h1>' + (Enc $title) + '</h1><p class="lead">' + (Enc $guide.lead.$lang) + '</p>' +
    $downloadsLink + '<h2>' + (Enc (Ui $lang 'steps')) + '</h2><ol class="steps">' + "`n    " + $steps + "`n  </ol>" +
    '<h2>' + (Enc (Ui $lang 'notes')) + '</h2><ul class="check-list">' + "`n    " + $notes + "`n  </ul></article>"
  $howSteps = @()
  foreach ($s in $guide.steps.$lang) { $howSteps += @{ '@type' = 'HowToStep'; text = $s } }
  $ld = @{
    '@context' = 'https://schema.org'
    '@graph' = @(
      @{ '@type' = 'HowTo'; name = $title; description = $guide.lead.$lang; inLanguage = $lang; step = $howSteps },
      (BreadLd $crumbs)
    )
  }
  Page $lang $rel ($title + ' - Windows Lite Apps') $guide.lead.$lang $body $ld 'assets/og-image.png' $title $true $true
}

function GuidesIndex([string]$lang) {
  $b = Base $lang
  $items = foreach ($g in $data.guides) {
    '<li><a href="' + $SitePath + $b + 'guides/' + $g.id + '/">' + (Enc $g.title.$lang) + '</a><br><span class="fine-print">' + (Enc $g.lead.$lang) + '</span></li>'
  }
  $crumbs = @(
    @{ l = (Ui $lang 'home'); h = $SitePath + $b; u = $SiteUrl + $b },
    @{ l = (Ui $lang 'guides'); h = $null; u = $SiteUrl + $b + 'guides/' }
  )
  $body = (Crumbs $lang $crumbs) + "`n" +
    '<section class="section"><div class="section-head"><h1>' + (Enc (Ui $lang 'guidesTitle')) + '</h1><p>' + (Enc (Ui $lang 'guidesLead')) + '</p></div>' +
    '<ul class="check-list guide-list">' + ($items -join "`n") + '</ul></section>'
  $ld = @{ '@context' = 'https://schema.org'; '@graph' = @(BreadLd $crumbs) }
  Page $lang ($b + 'guides/index.html') ((Ui $lang 'guidesTitle') + ' - Windows Lite Apps') (Ui $lang 'guidesLead') $body $ld 'assets/og-image.png' (Ui $lang 'guidesTitle') $true $true
}

function ChangelogPage([string]$lang) {
  $b = Base $lang
  $entries = foreach ($e in $data.changelog) {
    '<article class="entry" id="' + (Enc $e.id) + '"><p class="fine-print"><time datetime="' + $e.date + '">' + $e.date + '</time></p><h2>' + (Enc $e.title.$lang) + '</h2><p>' + (Enc $e.text.$lang) + '</p></article>'
  }
  $crumbs = @(
    @{ l = (Ui $lang 'home'); h = $SitePath + $b; u = $SiteUrl + $b },
    @{ l = (Ui $lang 'changelog'); h = $null; u = $SiteUrl + $b + 'changelog/' }
  )
  $body = (Crumbs $lang $crumbs) + "`n" +
    '<section class="section"><div class="section-head"><h1>' + (Enc (Ui $lang 'changelogTitle')) + '</h1><p>' + (Enc (Ui $lang 'changelogLead')) + '</p></div>' +
    ($entries -join "`n") + '</section>'
  $ld = @{ '@context' = 'https://schema.org'; '@graph' = @(BreadLd $crumbs) }
  Page $lang ($b + 'changelog/index.html') ((Ui $lang 'changelogTitle') + ' - Windows Lite Apps') (Ui $lang 'changelogLead') $body $ld 'assets/og-image.png' (Ui $lang 'changelogTitle') $true $true
}

function Feed([string]$lang) {
  $b = Base $lang
  $updated = $data.changelog[0].date + 'T00:00:00Z'
  $lines = @('<?xml version="1.0" encoding="utf-8"?>', '<feed xmlns="http://www.w3.org/2005/Atom" xml:lang="' + $lang + '">',
    '  <title>Windows Lite Apps - ' + (Enc (Ui $lang 'changelogTitle')) + '</title>',
    '  <link href="' + $SiteUrl + $b + '"/>',
    '  <link rel="self" type="application/atom+xml" href="' + $SiteUrl + $b + 'feed.xml"/>',
    '  <id>' + $SiteUrl + $b + '</id>',
    '  <updated>' + $updated + '</updated>',
    '  <author><name>Simonfas</name><uri>https://simonfas.dk</uri></author>')
  foreach ($e in $data.changelog) {
    $entryUrl = $SiteUrl + $b + 'changelog/#' + (Enc $e.id)
    $lines += '  <entry>'
    $lines += '    <title>' + (Enc $e.title.$lang) + '</title>'
    $lines += '    <link href="' + $entryUrl + '"/>'
    $lines += '    <id>' + $entryUrl + '</id>'
    $lines += '    <updated>' + $e.date + 'T00:00:00Z</updated>'
    $lines += '    <summary>' + (Enc $e.text.$lang) + '</summary>'
    $lines += '  </entry>'
  }
  $lines += '</feed>'
  $rel = $b + 'feed.xml'
  Put $rel (($lines -join "`n") + "`n")
}

function DownloadsPage([string]$lang) {
  $b = Base $lang
  $release = $data.installerRelease
  $tag = [Uri]::EscapeDataString($release.tag)
  $culture = @{ en = 'en-US'; da = 'da-DK' }
  $rows = foreach ($asset in $release.assets) {
    $url = $repo + '/releases/download/' + $tag + '/' + [Uri]::EscapeDataString($asset.file)
    '<tr role="row"><th role="rowheader" scope="row" data-label="' + (Enc (Ui $lang 'edition')) + '">' + (Enc $asset.edition) + '</th>' +
      '<td role="cell" data-label="' + (Enc (Ui $lang 'file')) + '"><a href="' + $url + '">' + (Enc $asset.file) + '</a></td>' +
      '<td role="cell" data-label="' + (Enc (Ui $lang 'size')) + '">' + $asset.size.ToString('N0', [Globalization.CultureInfo]::GetCultureInfo($culture[$lang])) + ' bytes</td>' +
      '<td role="cell" data-label="' + (Enc (Ui $lang 'sha')) + '"><code>' + (Enc $asset.sha256) + '</code></td></tr>'
  }
  $crumbs = @(
    @{ l = (Ui $lang 'home'); h = $SitePath + $b; u = $SiteUrl + $b },
    @{ l = (Ui $lang 'downloads'); h = $null; u = $SiteUrl + $b + 'downloads/' }
  )
  $head = foreach ($key in 'edition', 'file', 'size', 'sha') {
    '<th role="columnheader" scope="col">' + (Enc (Ui $lang $key)) + '</th>'
  }
  $guideLinks = foreach ($guide in $data.guides) {
    '<li><a href="' + $SitePath + $b + 'guides/' + $guide.id + '/">' + (Enc $guide.title.$lang) + '</a></li>'
  }
  $body = (Crumbs $lang $crumbs) + "`n" +
    '<section class="section"><div class="section-head"><h1>' + (Enc (Ui $lang 'downloadsTitle')) + '</h1><p>' + (Enc (Ui $lang 'downloadsLead')) + '</p></div>' +
    '<p>' + (Enc (Ui $lang 'findSystemType')) + '</p>' +
    '<p><strong>' + (Enc $release.title) + '</strong> &middot; <a href="' + $repo + '/releases/tag/' + $tag + '">' + (Enc (Ui $lang 'releaseNotes')) + '</a></p>' +
    '<div class="table-wrap"><table class="downloads" role="table"><thead role="rowgroup"><tr role="row">' + ($head -join '') + '</tr></thead><tbody role="rowgroup">' + ($rows -join '') + '</tbody></table></div>' +
    '<div class="download-help"><h2>' + (Enc (Ui $lang 'verifyInstaller')) + '</h2><p>' + (Enc (Ui $lang 'verifyLead')) + '</p>' +
    '<p><code>Get-FileHash -Algorithm SHA256 -LiteralPath ".\WindowsLiteInstaller11.exe"</code></p>' +
    '<h2>' + (Enc (Ui $lang 'downloadsHelp')) + '</h2><ul class="check-list">' + ($guideLinks -join '') +
    '<li><a href="' + $SitePath + $b + '#status">' + (Enc (Ui $lang 'testStatus')) + '</a></li>' +
    '<li><a href="' + $repo + '/issues">' + (Enc (Ui $lang 'reportIssue')) + '</a></li></ul></div></section>'
  $ld = @{ '@context' = 'https://schema.org'; '@graph' = @(BreadLd $crumbs) }
  Page $lang ($b + 'downloads/index.html') ((Ui $lang 'downloadsTitle') + ' - Windows Lite Apps') (Ui $lang 'downloadsLead') $body $ld 'assets/og-image.png' (Ui $lang 'downloadsTitle') $true $true
}

function NotFoundPage {
  $crumbs = @()
  $body = '<section class="section notfound"><h1>' + (Enc (Ui 'en' 'notFoundTitle')) + '</h1><p>' + (Enc (Ui 'en' 'notFoundText')) + '</p>' +
    '<p class="hero-actions"><a class="button primary" href="' + $SitePath + '">' + (Enc (Ui 'en' 'home')) + '</a> <a class="button" href="' + $SitePath + 'apps/">' + (Enc (Ui 'en' 'apps')) + '</a></p></section>'
  Page 'en' '404.html' ((Ui 'en' 'notFoundTitle') + ' - Windows Lite Apps') (Ui 'en' 'notFoundText') $body $null 'assets/og-image.png' 'Windows Lite Apps' $false $false
}

function PatchHome([string]$lang, [string]$file) {
  $path = Join-Path $root $file
  $html = [IO.File]::ReadAllText($path, $utf8)
  $b = Base $lang
  $html = [regex]::Replace($html, '<details class="menu-mobile">.*?</details>\s*', '', 'Singleline')
  $m = [regex]::Match($html, '<nav class="site-nav".*?</nav>', 'Singleline')
  if ($m.Success) {
    $sw = $SitePath + 'da/'
    if ($lang -eq 'da') { $sw = $SitePath }
    $html = $html.Substring(0, $m.Index) + (NavHtml $lang $sw) + $html.Substring($m.Index + $m.Length)
  }
  foreach ($app in $data.apps) {
    $nm = $app.name.$lang
    $href = $SitePath + $b + 'apps/' + $app.id + '/'
    $pattern = '<h3>(?:<a href="[^"]*">)?' + [regex]::Escape($nm) + '(?:</a>)?</h3>(\s*)<p>[^<]*</p>'
    $html = [regex]::Replace($html, $pattern, {
      param($match)
      '<h3><a href="' + $href + '">' + $nm + '</a></h3>' + $match.Groups[1].Value + '<p>' + (Enc $app.summary.$lang) + '</p>'
    })
  }
  if ($html -notmatch 'blob/main/LICENSE') {
    $html = $html.Replace('</footer>', '<p><a href="' + $repo + '/blob/main/LICENSE">MIT License</a></p>' + "`n</footer>")
  }
  if ($html -notmatch '"license"') {
    $html = $html.Replace('"programmingLanguage": "Rust",', '"programmingLanguage": "Rust",' + "`n        " + '"license": "https://opensource.org/licenses/MIT",')
  }
  $html = [regex]::Replace($html, '<link rel="alternate" type="application/atom\+xml"[^>]*>\s*', '')
  $html = $html.Replace('</head>', '<link rel="alternate" type="application/atom+xml" title="Windows Lite Apps" href="' + $SitePath + $b + 'feed.xml">' + "`n</head>")
  [IO.File]::WriteAllText($path, $html, $utf8)
  [void]$written.Add($file)
}

function MakeSitemap {
  $x = New-Object System.Text.StringBuilder
  [void]$x.Append('<?xml version="1.0" encoding="UTF-8"?>' + "`n" + '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">' + "`n")
  foreach ($p in $pages) {
    $loc = Canon $p.rel
    [void]$x.Append('  <url>' + "`n" + '    <loc>' + $loc + '</loc>' + "`n" + '    <lastmod>' + $today + '</lastmod>' + "`n")
    if ($p.alt) {
      $enRel = $p.rel; $daRel = $p.alt
      if ($p.lang -eq 'da') { $enRel = $p.alt; $daRel = $p.rel }
      [void]$x.Append('    <xhtml:link rel="alternate" hreflang="en" href="' + (Canon $enRel) + '"/>' + "`n")
      [void]$x.Append('    <xhtml:link rel="alternate" hreflang="da" href="' + (Canon $daRel) + '"/>' + "`n")
      [void]$x.Append('    <xhtml:link rel="alternate" hreflang="x-default" href="' + (Canon $enRel) + '"/>' + "`n")
    }
    [void]$x.Append('  </url>' + "`n")
  }
  [void]$x.Append('</urlset>' + "`n")
  Put 'sitemap.xml' $x.ToString()
}

function MakeLlms {
  $lines = New-Object System.Collections.ArrayList
  [void]$lines.Add('# Windows Lite Apps')
  [void]$lines.Add('')
  [void]$lines.Add('> Windows Lite Apps is a collection of nine small, native Windows apps written in Rust against the Win32 API for Windows 10 and Windows 11 on x64 and ARM64. They are lightweight alternatives to everyday tools: Notepad, Calculator, Paint, Photo Viewer, Snipping Tool, Sticky Notes, Time, Task Manager and File Explorer. No Electron, no web view, no accounts and no telemetry. Installers are per-user and need no administrator rights. The source code is on GitHub.')
  [void]$lines.Add('')
  [void]$lines.Add('The website is available in English (default) and Danish (/da/). Facts come from the project README files; each app has its own version number.')
  [void]$lines.Add('')
  [void]$lines.Add('## Key facts')
  [void]$lines.Add('')
  [void]$lines.Add('- Author: Simonfas (https://simonfas.dk, https://github.com/Simonfas)')
  [void]$lines.Add('- Source code: ' + $repo)
  [void]$lines.Add('- Platforms: Windows 10 and Windows 11, x64 and ARM64. Four installers, each with only the nine apps for its edition.')
  [void]$lines.Add('- Language: Rust, Win32, GDI, RichEdit, WIC, Media Foundation. No Electron, WebView, .NET runtime or browser engine.')
  [void]$lines.Add('- Runtime: the apps make no network requests and have no telemetry or accounts. Only the installer contacts GitHub, to download source code, unless --no-source is used.')
  [void]$lines.Add('- Installation: per-user under %LOCALAPPDATA%\Programs\WindowsLiteApps, with Start menu entries and Settings > Apps entries. No administrator rights.')
  [void]$lines.Add('- Built-in app replacement: optional, off by default, per user and reversible. It redirects shell launches such as old shortcuts to notepad.exe or taskmgr.exe. It does not change document file associations, Store app tiles, or direct launches from cmd.exe or PowerShell.')
  [void]$lines.Add('- License: MIT License, see ' + $repo + '/blob/main/LICENSE')
  [void]$lines.Add('- Testing: x64 installers were run end to end on Windows 10 (build 19044). ARM64 builds are cross-compiled and checked as ARM64 binaries, but not yet run on ARM64 hardware. The Windows 11 installer has not yet been run on a real Windows 11 machine. Binaries are not code-signed.')
  [void]$lines.Add('')
  [void]$lines.Add('## Apps')
  [void]$lines.Add('')
  foreach ($app in $data.apps) {
    [void]$lines.Add('- [' + $app.name.en + '](' + (Canon ('apps/' + $app.id + '/index.html')) + '): ' + $app.summary.en + ' Version ' + $app.version + '. ' + $app.edition.en + '.')
  }
  [void]$lines.Add('')
  [void]$lines.Add('## Guides')
  [void]$lines.Add('')
  foreach ($g in $data.guides) { [void]$lines.Add('- [' + $g.title.en + '](' + (Canon ('guides/' + $g.id + '/index.html')) + ')') }
  [void]$lines.Add('')
  [void]$lines.Add('## Other pages')
  [void]$lines.Add('')
  [void]$lines.Add('- [Downloads and SHA-256 checksums](' + (Canon 'downloads/index.html') + ')')
  [void]$lines.Add('- [Published installers: ' + $data.installerRelease.title + '](' + $repo + '/releases/tag/' + [Uri]::EscapeDataString($data.installerRelease.tag) + ')')
  [void]$lines.Add('- [Bug reports and feedback](' + $repo + '/issues)')
  [void]$lines.Add('- [Changelog](' + (Canon 'changelog/index.html') + ')')
  [void]$lines.Add('- [Atom feed](' + $SiteUrl + 'feed.xml)')
  [void]$lines.Add('- [Full text for language models](' + $SiteUrl + 'llms-full.txt)')
  [void]$lines.Add('')
  [void]$lines.Add('## Danish version')
  [void]$lines.Add('')
  [void]$lines.Add('- [Forside (dansk)](' + $SiteUrl + 'da/)')
  [void]$lines.Add('- [Apps (dansk)](' + $SiteUrl + 'da/apps/)')
  [void]$lines.Add('- [Downloads og SHA-256 (dansk)](' + $SiteUrl + 'da/downloads/)')
  [void]$lines.Add('- [Guides (dansk)](' + $SiteUrl + 'da/guides/)')
  [void]$lines.Add('- [Atom-feed (dansk)](' + $SiteUrl + 'da/feed.xml)')
  Put 'llms.txt' (($lines -join "`n") + "`n")

  $full = New-Object System.Collections.ArrayList
  [void]$full.Add('# Windows Lite Apps - full text (English)')
  [void]$full.Add('Source: ' + $SiteUrl + ' | Code: ' + $repo + ' | Updated ' + $today)
  [void]$full.Add('')
  foreach ($app in $data.apps) {
    [void]$full.Add('## ' + $app.name.en + ' ' + $app.version)
    [void]$full.Add('Page: ' + (Canon ('apps/' + $app.id + '/index.html')))
    [void]$full.Add('Edition: ' + $app.edition.en)
    [void]$full.Add($app.summary.en)
    foreach ($f in $app.features.en) { [void]$full.Add('- ' + $f) }
    if ($app.variant) { [void]$full.Add('Variant: ' + $app.variant.label.en + '. ' + $app.variant.note.en) }
    [void]$full.Add('')
  }
  [void]$full.Add('## Guides')
  foreach ($g in $data.guides) {
    [void]$full.Add('### ' + $g.title.en)
    [void]$full.Add($g.lead.en)
    $n = 0
    foreach ($s in $g.steps.en) { $n++; [void]$full.Add($n.ToString() + '. ' + $s) }
    foreach ($s in $g.notes.en) { [void]$full.Add('Note: ' + $s) }
    [void]$full.Add('')
  }
  [void]$full.Add('## Changelog')
  foreach ($e in $data.changelog) { [void]$full.Add($e.date + ' - ' + $e.title.en + ': ' + $e.text.en) }
  Put 'llms-full.txt' (($full -join "`n") + "`n")
}

function EnsureIndexNowKey {
  $existing = Get-ChildItem -Path $root -Filter '*.txt' | Where-Object { $_.Name -match '^[a-f0-9]{32}\.txt$' }
  if (-not $existing) {
    $key = [guid]::NewGuid().ToString('N')
    Put ($key + '.txt') $key
  }
}

function Validate {
  $missing = New-Object System.Collections.ArrayList
  Get-ChildItem -Path $root -Recurse -Filter '*.html' | ForEach-Object {
    $txt = [IO.File]::ReadAllText($_.FullName, $utf8)
    foreach ($mm in [regex]::Matches($txt, '(?:href|src)="([^"#?]+)"')) {
      $u = $mm.Groups[1].Value
      if ($u.StartsWith($SitePath)) {
        $p = $u.Substring($SitePath.Length)
        if ($p -eq '' -or $p.EndsWith('/')) { $p = $p + 'index.html' }
        if (-not (Test-Path (Join-Path $root ($p -replace '/', '\')))) { [void]$missing.Add($_.Name + ' -> ' + $u) }
      }
    }
  }
  return $missing
}

# --- build ---

if (-not $SkipOg) {
  foreach ($app in $data.apps) { foreach ($lang in 'en', 'da') { MakeOg $app $lang } }
}

foreach ($app in $data.apps) { foreach ($lang in 'en', 'da') { AppPage $app $lang } }
foreach ($lang in 'en', 'da') {
  AppsIndex $lang
  GuidesIndex $lang
  foreach ($g in $data.guides) { GuidePage $g $lang }
  ChangelogPage $lang
  Feed $lang
  DownloadsPage $lang
}
NotFoundPage

[void]$pages.Add(@{ rel = 'index.html'; lang = 'en'; alt = 'da/index.html' })
[void]$pages.Add(@{ rel = 'da/index.html'; lang = 'da'; alt = 'index.html' })
PatchHome 'en' 'index.html'
PatchHome 'da' 'da\index.html'

MakeSitemap
MakeLlms
EnsureIndexNowKey

$missing = Validate
Write-Output ("Generated or updated {0} files." -f $written.Count)
if ($missing.Count -gt 0) {
  Write-Output ("BROKEN LINKS ({0}):" -f $missing.Count)
  $missing | ForEach-Object { Write-Output ("  " + $_) }
  exit 1
}
Write-Output 'All internal links resolve.'
