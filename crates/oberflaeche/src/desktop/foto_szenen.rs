//! Gezeichnete „Fotos“ vom Sommerfest: Titel und Zeichnung (viewBox 0 0 320 200).

pub const FOTOS: [(&str, &str); 6] = [
    (
        "Girlanden im Garten",
        r##"<defs><linearGradient id="h9fd3ff" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#9fd3ff"/>
<stop offset="1" stop-color="#e4f3ff"/>
</linearGradient>
</defs>
<rect width="320" height="200" fill="url(#h9fd3ff)"/>
<rect y="140" width="320" height="60" fill="#6cc070"/>
<path d="M0 30 Q80 80 160 30 T320 30" fill="none" stroke="#7a5a3a" stroke-width="2"/>
<path d="M20 40 l10 0 l-5 18z" fill="#ff6b6b"/>
<path d="M60 48 l10 0 l-5 18z" fill="#ffd54a"/>
<path d="M100 40 l10 0 l-5 18z" fill="#4fa8f0"/>
<path d="M140 48 l10 0 l-5 18z" fill="#7bd389"/>
<path d="M180 40 l10 0 l-5 18z" fill="#ff6b6b"/>
<path d="M220 48 l10 0 l-5 18z" fill="#ffd54a"/>
<path d="M260 40 l10 0 l-5 18z" fill="#4fa8f0"/>
<path d="M300 48 l10 0 l-5 18z" fill="#7bd389"/>
<rect x="60" y="110" width="200" height="12" rx="3" fill="#a9754a"/>
<rect x="75" y="122" width="8" height="40" fill="#7a5233"/>
<rect x="237" y="122" width="8" height="40" fill="#7a5233"/>
<circle cx="120" cy="100" r="10" fill="#ff8a65"/>
<circle cx="200" cy="100" r="10" fill="#ffd54a"/>"##,
    ),
    (
        "Sonnenuntergang",
        r##"<defs><linearGradient id="hff9a6b" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ff9a6b"/>
<stop offset="1" stop-color="#ffe3a0"/>
</linearGradient>
</defs>
<rect width="320" height="200" fill="url(#hff9a6b)"/>
<circle cx="220" cy="120" r="34" fill="#fff3b0"/>
<path d="M0 140 Q60 110 120 140 T240 140 T320 130 V200 H0z" fill="#4a7f5a"/>
<path d="M0 165 Q80 145 160 165 T320 160 V200 H0z" fill="#2f5f45"/>
<path d="M40 140 l10-30 l10 30z M52 140 l12-38 l12 38z" fill="#244d38"/>"##,
    ),
    (
        "Luftballons",
        r##"<defs><linearGradient id="hb9e0ff" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#b9e0ff"/>
<stop offset="1" stop-color="#f0f9ff"/>
</linearGradient>
</defs>
<rect width="320" height="200" fill="url(#hb9e0ff)"/>
<g>
<ellipse cx="70" cy="70" rx="20" ry="25" fill="#ff6b6b"/>
<path d="M70 95 Q78 150 160 190" fill="none" stroke="#8892a0" stroke-width="1.3"/>
</g>
<g>
<ellipse cx="120" cy="50" rx="20" ry="25" fill="#ffd54a"/>
<path d="M120 75 Q128 150 160 190" fill="none" stroke="#8892a0" stroke-width="1.3"/>
</g>
<g>
<ellipse cx="170" cy="75" rx="20" ry="25" fill="#4fa8f0"/>
<path d="M170 100 Q178 150 160 190" fill="none" stroke="#8892a0" stroke-width="1.3"/>
</g>
<g>
<ellipse cx="220" cy="55" rx="20" ry="25" fill="#7bd389"/>
<path d="M220 80 Q228 150 160 190" fill="none" stroke="#8892a0" stroke-width="1.3"/>
</g>
<g>
<ellipse cx="260" cy="85" rx="20" ry="25" fill="#c58af0"/>
<path d="M260 110 Q268 150 160 190" fill="none" stroke="#8892a0" stroke-width="1.3"/>
</g>
<rect y="180" width="320" height="20" fill="#6cc070"/>"##,
    ),
    (
        "Kuchenbüfett",
        r##"<rect width="320" height="200" fill="#fff0dc"/>
<rect y="120" width="320" height="80" fill="#c98b5a"/>
<rect x="70" y="95" width="120" height="30" rx="4" fill="#f4c27a"/>
<rect x="70" y="80" width="120" height="18" rx="4" fill="#fff"/>
<circle cx="100" cy="76" r="6" fill="#e0405a"/>
<circle cx="130" cy="74" r="6" fill="#e0405a"/>
<circle cx="160" cy="76" r="6" fill="#e0405a"/>
<rect x="220" y="100" width="50" height="26" rx="4" fill="#8a5a3a"/>
<rect x="224" y="92" width="42" height="12" rx="4" fill="#f7e6c8"/>
<path d="M0 60h320" stroke="#e8c9a0" stroke-width="2"/>
<circle cx="40" cy="30" r="10" fill="#ffd54a"/>"##,
    ),
    (
        "Lampions am Abend",
        r##"<defs><linearGradient id="h1f2f5c" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#1f2f5c"/>
<stop offset="1" stop-color="#5b6fa8"/>
</linearGradient>
</defs>
<rect width="320" height="200" fill="url(#h1f2f5c)"/>
<path d="M0 40 Q160 90 320 40" fill="none" stroke="#c9d3ea" stroke-width="1.5"/>
<g>
<ellipse cx="40" cy="69" rx="15" ry="18" fill="#ff6b6b" opacity="0.95"/>
<rect x="34" y="53" width="12" height="4" fill="#444"/>
</g>
<g>
<ellipse cx="95" cy="86" rx="15" ry="18" fill="#ffd54a" opacity="0.95"/>
<rect x="89" y="70" width="12" height="4" fill="#444"/>
</g>
<g>
<ellipse cx="160" cy="92" rx="15" ry="18" fill="#7bd389" opacity="0.95"/>
<rect x="154" y="76" width="12" height="4" fill="#444"/>
</g>
<g>
<ellipse cx="225" cy="86" rx="15" ry="18" fill="#4fa8f0" opacity="0.95"/>
<rect x="219" y="70" width="12" height="4" fill="#444"/>
</g>
<g>
<ellipse cx="280" cy="69" rx="15" ry="18" fill="#ff9a6b" opacity="0.95"/>
<rect x="274" y="53" width="12" height="4" fill="#444"/>
</g>
<rect y="160" width="320" height="40" fill="#233c33"/>
<circle cx="30" cy="175" r="2" fill="#ffd54a"/>
<circle cx="80" cy="175" r="2" fill="#ffd54a"/>
<circle cx="140" cy="175" r="2" fill="#ffd54a"/>
<circle cx="200" cy="175" r="2" fill="#ffd54a"/>
<circle cx="250" cy="175" r="2" fill="#ffd54a"/>
<circle cx="295" cy="175" r="2" fill="#ffd54a"/>"##,
    ),
    (
        "Blumenwiese",
        r##"<defs><linearGradient id="h8ccaf5" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8ccaf5"/>
<stop offset="1" stop-color="#dff1ff"/>
</linearGradient>
</defs>
<rect width="320" height="200" fill="url(#h8ccaf5)"/>
<path d="M0 110 Q80 80 160 110 T320 100 V200 H0z" fill="#79c36b"/>
<rect y="140" width="320" height="60" fill="#5fae58"/>
<g>
<path d="M40 150 v22" stroke="#2f7f3c" stroke-width="2"/>
<circle cx="40" cy="150" r="8" fill="#ff6b6b"/>
<circle cx="40" cy="150" r="3" fill="#a05a1a"/>
</g>
<g>
<path d="M90 170 v22" stroke="#2f7f3c" stroke-width="2"/>
<circle cx="90" cy="170" r="8" fill="#ffd54a"/>
<circle cx="90" cy="170" r="3" fill="#a05a1a"/>
</g>
<g>
<path d="M140 150 v22" stroke="#2f7f3c" stroke-width="2"/>
<circle cx="140" cy="150" r="8" fill="#fff"/>
<circle cx="140" cy="150" r="3" fill="#a05a1a"/>
</g>
<g>
<path d="M190 175 v22" stroke="#2f7f3c" stroke-width="2"/>
<circle cx="190" cy="175" r="8" fill="#ff8ac0"/>
<circle cx="190" cy="175" r="3" fill="#a05a1a"/>
</g>
<g>
<path d="M240 150 v22" stroke="#2f7f3c" stroke-width="2"/>
<circle cx="240" cy="150" r="8" fill="#ffd54a"/>
<circle cx="240" cy="150" r="3" fill="#a05a1a"/>
</g>
<g>
<path d="M285 168 v22" stroke="#2f7f3c" stroke-width="2"/>
<circle cx="285" cy="168" r="8" fill="#ff6b6b"/>
<circle cx="285" cy="168" r="3" fill="#a05a1a"/>
</g>
<circle cx="270" cy="35" r="18" fill="#ffe27a"/>"##,
    ),
];
