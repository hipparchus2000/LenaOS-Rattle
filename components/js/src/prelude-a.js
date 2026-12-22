// LenaOS browser prelude: the "don't-care list" APIs,
// implemented in-tree in JS on top of the engine's existing
// primitives. Evaluated once per JS context.
//
// Honest remainders (also in docs/BROWSER-COMPLIANCE.md):
//  - WeakMap/WeakSet hold strong references (no ephemeron GC
//    in this engine); semantics otherwise follow the spec.
//  - Atomics is single-threaded: operations are plain
//    read-modify-write, wait() throws on the main thread as
//    the spec requires, notify() wakes nobody (returns 0).
//  - Intl covers en-GB/en-US formatting properly and other
//    locales approximately (grouping/decimal separators for
//    common locales, English month/weekday names).
//  - Temporal: ISO calendar, UTC and fixed-offset zones.
//    Named IANA zones other than UTC throw RangeError rather
//    than silently computing wrong offsets. No BigInt in
//    this engine, so epochNanoseconds is a Number.
//  - IndexedDB persists to localStorage (JSON values);
//    structured-clone types beyond JSON (Blob, Date, Map...)
//    are stored by their JSON form. In-memory fallback.
//  - Workers run on the same thread in a closure scope:
//    message passing and lifecycle are real, isolation and
//    parallelism are not. Blob/data: URLs only.
//  - Service workers: registration lifecycle is real, but
//    the worker script is not executed and fetches are not
//    intercepted (controller stays null).
//  - WebRTC: same-page loopback signalling + data channels.
//    No network, no media tracks (getUserMedia absent).
//  - XR: presence detection only; no headset, sessions
//    reject with NotSupportedError.
//  - WebAssembly: core spec interpreter (see wasm.rs); no
//    SIMD/threads/GC. Exported memory buffer is a copy.
//  - Shadow DOM content is not rendered and slots do not
//    distribute (native side, js.rs).
(function () {
'use strict';
var G = globalThis;
function def(name, value) {
  if (typeof G[name] === 'undefined') G[name] = value;
}
function isObj(v) {
  return (typeof v === 'object' && v !== null) ||
         typeof v === 'function';
}

// ---------------- WeakMap / WeakSet ----------------
function WeakMap(iterable) {
  if (!(this instanceof WeakMap)) {
    throw new TypeError("Constructor WeakMap requires 'new'");
  }
  this._entries = [];
  if (iterable != null) {
    var self = this;
    iterable.forEach(function (pair) { self.set(pair[0], pair[1]); });
  }
}
WeakMap.prototype.set = function (key, value) {
  if (!isObj(key)) throw new TypeError('Invalid value used as weak map key');
  for (var i = 0; i < this._entries.length; i++) {
    if (this._entries[i][0] === key) {
      this._entries[i][1] = value;
      return this;
    }
  }
  this._entries.push([key, value]);
  return this;
};
WeakMap.prototype.get = function (key) {
  for (var i = 0; i < this._entries.length; i++) {
    if (this._entries[i][0] === key) return this._entries[i][1];
  }
  return undefined;
};
WeakMap.prototype.has = function (key) {
  for (var i = 0; i < this._entries.length; i++) {
    if (this._entries[i][0] === key) return true;
  }
  return false;
};
WeakMap.prototype.delete = function (key) {
  for (var i = 0; i < this._entries.length; i++) {
    if (this._entries[i][0] === key) {
      this._entries.splice(i, 1);
      return true;
    }
  }
  return false;
};
function WeakSet(iterable) {
  if (!(this instanceof WeakSet)) {
    throw new TypeError("Constructor WeakSet requires 'new'");
  }
  this._items = [];
  if (iterable != null) {
    var self = this;
    iterable.forEach(function (v) { self.add(v); });
  }
}
WeakSet.prototype.add = function (value) {
  if (!isObj(value)) throw new TypeError('Invalid value used in weak set');
  if (!this.has(value)) this._items.push(value);
  return this;
};
WeakSet.prototype.has = function (value) {
  return this._items.indexOf(value) !== -1;
};
WeakSet.prototype.delete = function (value) {
  var i = this._items.indexOf(value);
  if (i === -1) return false;
  this._items.splice(i, 1);
  return true;
};
def('WeakMap', WeakMap);
def('WeakSet', WeakSet);

// ---------------- SharedArrayBuffer / Atomics ----------------
function SharedArrayBuffer(length) {
  // Single-threaded engine: a plain ArrayBuffer with the
  // right prototype chain. Atomics works on views of it.
  var buf = new ArrayBuffer(length);
  Object.setPrototypeOf(buf, SharedArrayBuffer.prototype);
  return buf;
}
SharedArrayBuffer.prototype = Object.create(ArrayBuffer.prototype);
Object.defineProperty(SharedArrayBuffer.prototype, 'byteLength', {
  get: function () { return this.byteLength; }
});
def('SharedArrayBuffer', SharedArrayBuffer);

function atomicCheck(ta, index) {
  if (!ta || typeof ta.length !== 'number' ||
      typeof ta.BYTES_PER_ELEMENT !== 'number') {
    throw new TypeError('Atomics: not an integer typed array');
  }
  var i = index | 0;
  if (i < 0 || i >= ta.length) {
    throw new RangeError('Atomics: index out of bounds');
  }
  return i;
}
var Atomics = {
  load: function (ta, index) { return ta[atomicCheck(ta, index)]; },
  store: function (ta, index, value) {
    var i = atomicCheck(ta, index);
    ta[i] = value;
    return ta[i];
  },
  add: function (ta, index, value) {
    var i = atomicCheck(ta, index);
    var old = ta[i]; ta[i] = old + value; return old;
  },
  sub: function (ta, index, value) {
    var i = atomicCheck(ta, index);
    var old = ta[i]; ta[i] = old - value; return old;
  },
  and: function (ta, index, value) {
    var i = atomicCheck(ta, index);
    var old = ta[i]; ta[i] = old & value; return old;
  },
  or: function (ta, index, value) {
    var i = atomicCheck(ta, index);
    var old = ta[i]; ta[i] = old | value; return old;
  },
  xor: function (ta, index, value) {
    var i = atomicCheck(ta, index);
    var old = ta[i]; ta[i] = old ^ value; return old;
  },
  exchange: function (ta, index, value) {
    var i = atomicCheck(ta, index);
    var old = ta[i]; ta[i] = value; return old;
  },
  compareExchange: function (ta, index, expected, replacement) {
    var i = atomicCheck(ta, index);
    var old = ta[i];
    if (old === expected) ta[i] = replacement;
    return old;
  },
  isLockFree: function (size) {
    return size === 1 || size === 2 || size === 4 || size === 8;
  },
  notify: function () { return 0; },
  wait: function () {
    throw new TypeError(
      'Atomics.wait cannot be called on the main thread');
  },
  waitAsync: function (ta, index, value) {
    var i = atomicCheck(ta, index);
    if (ta[i] !== value) {
      return { async: false, value: 'not-equal' };
    }
    return { async: true,
             value: new Promise(function () {}) };
  },
  pause: function () {}
};
def('Atomics', Atomics);

// ---------------- Intl ----------------
var LOCALE_SEP = {
  'en': [',', '.'], 'en-GB': [',', '.'], 'en-US': [',', '.'],
  'de': ['.', ','], 'de-DE': ['.', ','],
  'fr': [' ', ','], 'fr-FR': [' ', ','],
  'es': ['.', ','], 'it': ['.', ','], 'nl': ['.', ','],
  'sv': [' ', ','], 'pl': [' ', ','], 'ru': [' ', ','],
  'ja': [',', '.'], 'zh': [',', '.'], 'ko': [',', '.'],
  'pt': ['.', ','], 'hi': [',', '.']
};
var CURRENCY = {
  GBP: '£', USD: '$', EUR: '€', JPY: '¥', CNY: '¥',
  AUD: 'A$', CAD: 'C$', CHF: 'CHF ', SEK: 'kr ',
  NOK: 'kr ', DKK: 'kr ', PLN: 'zł ', INR: '₹', KRW: '₩'
};
function localeOf(locales) {
  if (!locales) return 'en-GB';
  if (Array.isArray(locales)) locales = locales[0];
  return String(locales || 'en-GB');
}
function sepFor(locale) {
  return LOCALE_SEP[locale] ||
         LOCALE_SEP[locale.split('-')[0]] || [',', '.'];
}
function groupInt(intPart, sep) {
  var neg = intPart.charAt(0) === '-';
  if (neg) intPart = intPart.slice(1);
  var out = '';
  while (intPart.length > 3) {
    out = sep + intPart.slice(-3) + out;
    intPart = intPart.slice(0, -3);
  }
  return (neg ? '-' : '') + intPart + out;
}
function formatNumber(value, locale, opts) {
  opts = opts || {};
  var sep = sepFor(locale);
  var style = opts.style || 'decimal';
  var minFrac = opts.minimumFractionDigits;
  var maxFrac = opts.maximumFractionDigits;
  if (style === 'currency') {
    if (minFrac === undefined) minFrac = 2;
    if (maxFrac === undefined) maxFrac = 2;
  } else if (style === 'percent') {
    value = value * 100;
    if (minFrac === undefined) minFrac = 0;
    if (maxFrac === undefined) maxFrac = 0;
  } else {
    if (minFrac === undefined) minFrac = 0;
    if (maxFrac === undefined) maxFrac = 3;
  }
  var minInt = opts.minimumIntegerDigits || 1;
  var notation = opts.notation || 'standard';
  var suffix = '';
  if (notation === 'compact') {
    var abs = Math.abs(value);
    if (abs >= 1e9) { value /= 1e9; suffix = 'B'; }
    else if (abs >= 1e6) { value /= 1e6; suffix = 'M'; }
    else if (abs >= 1e3) { value /= 1e3; suffix = 'K'; }
    if (opts.maximumFractionDigits === undefined) maxFrac = 1;
  }
  if (!isFinite(value)) {
    return (value < 0 ? '-' : '') + '∞';
  }
  var fixed = Math.abs(value).toFixed(maxFrac);
  // Trim trailing zeros down to minFrac.
  if (maxFrac > minFrac && fixed.indexOf('.') !== -1) {
    var parts = fixed.split('.');
    var frac = parts[1];
    while (frac.length > minFrac &&
           frac.charAt(frac.length - 1) === '0') {
      frac = frac.slice(0, -1);
    }
    fixed = frac ? parts[0] + '.' + frac : parts[0];
  }
  var dot = fixed.indexOf('.');
  var intPart = dot === -1 ? fixed : fixed.slice(0, dot);
  var fracPart = dot === -1 ? '' : fixed.slice(dot + 1);
  while (intPart.length < minInt) intPart = '0' + intPart;
  if (opts.useGrouping !== false) intPart = groupInt(intPart, sep[0]);
  var out = intPart + (fracPart ? sep[1] + fracPart : '');
  if (value < 0 || (value === 0 && 1 / value < 0)) out = '-' + out;
  out += suffix;
  if (style === 'percent') out += '%';
  if (style === 'currency') {
    var sym = CURRENCY[opts.currency] || (opts.currency + ' ');
    if (out.charAt(0) === '-') out = '-' + sym + out.slice(1);
    else out = sym + out;
  }
  if (style === 'unit' && opts.unit) out += ' ' + opts.unit;
  return out;
}
function NumberFormat(locales, options) {
  if (!(this instanceof NumberFormat)) {
    return new NumberFormat(locales, options);
  }
  this._locale = localeOf(locales);
  this._options = options || {};
  var self = this;
  this.format = function (v) {
    return formatNumber(Number(v), self._locale, self._options);
  };
}
NumberFormat.prototype.formatToParts = function (v) {
  return [{ type: 'literal', value: this.format(v) }];
};
NumberFormat.prototype.resolvedOptions = function () {
  var o = { locale: this._locale, numberingSystem: 'latn',
            style: this._options.style || 'decimal',
            useGrouping: this._options.useGrouping !== false };
  if (this._options.currency) o.currency = this._options.currency;
  return o;
};
NumberFormat.supportedLocalesOf = function (locales) {
  return Array.isArray(locales) ? locales.slice() : [locales];
};

var MONTHS = ['January', 'February', 'March', 'April', 'May',
  'June', 'July', 'August', 'September', 'October',
  'November', 'December'];
var MONTHS_SHORT = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun',
  'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
var DAYS = ['Sunday', 'Monday', 'Tuesday', 'Wednesday',
  'Thursday', 'Friday', 'Saturday'];
var DAYS_SHORT = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
function pad2(n) { return (n < 10 ? '0' : '') + n; }
function formatDate(date, locale, opts) {
  opts = opts || {};
  var d = (date instanceof Date) ? date : new Date(date);
  if (isNaN(d.getTime())) throw new RangeError('Invalid time value');
  var useUTC = opts.timeZone === 'UTC' || opts.timeZone === 'Etc/UTC';
  var get = function (name) {
    return useUTC ? d['getUTC' + name]() : d['get' + name]();
  };
  var year = get('FullYear'), month = get('Month'),
      day = get('Date'), dow = get('Day');
  var hour = get('Hours'), minute = get('Minutes'),
      second = get('Seconds');
  var anyField = opts.year || opts.month || opts.day ||
    opts.weekday || opts.hour || opts.minute || opts.second ||
    opts.dateStyle || opts.timeStyle;
  if (!anyField) {
    opts = { year: 'numeric', month: 'numeric', day: 'numeric' };
  }
  var parts = [];
  var dateStyle = opts.dateStyle;
  var timeStyle = opts.timeStyle;
  if (dateStyle) {
    if (dateStyle === 'full') {
      parts.push(DAYS[dow] + ', ' + day + ' ' + MONTHS[month] +
                 ' ' + year);
    } else if (dateStyle === 'long') {
      parts.push(day + ' ' + MONTHS[month] + ' ' + year);
    } else if (dateStyle === 'medium') {
      parts.push(day + ' ' + MONTHS_SHORT[month] + ' ' + year);
    } else {
      parts.push(pad2(day) + '/' + pad2(month + 1) + '/' + year);
    }
  } else {
    var dateParts = [];
    if (opts.weekday) {
      dateParts.push(opts.weekday === 'long' ? DAYS[dow]
        : opts.weekday === 'narrow' ? DAYS[dow].charAt(0)
        : DAYS_SHORT[dow]);
    }
    var usOrder = locale === 'en-US';
    var dayStr = opts.day === '2-digit' ? pad2(day) : String(day);
    var monthStr = null;
    if (opts.month === 'long') monthStr = MONTHS[month];
    else if (opts.month === 'short') monthStr = MONTHS_SHORT[month];
    else if (opts.month === 'narrow') monthStr = MONTHS[month].charAt(0);
    else if (opts.month === '2-digit') monthStr = pad2(month + 1);
    else if (opts.month) monthStr = String(month + 1);
    var yearStr = opts.year === '2-digit'
      ? pad2(year % 100) : String(year);
    if (opts.day && monthStr !== null && opts.year) {
      if (opts.month === 'long' || opts.month === 'short') {
        dateParts.push(usOrder
          ? monthStr + ' ' + dayStr + ', ' + yearStr
          : dayStr + ' ' + monthStr + ' ' + yearStr);
      } else {
        dateParts.push(usOrder
          ? monthStr + '/' + dayStr + '/' + yearStr
          : dayStr + '/' + monthStr + '/' + yearStr);
      }
    } else {
      if (opts.day) dateParts.push(dayStr);
      if (monthStr !== null) dateParts.push(monthStr);
      if (opts.year) dateParts.push(yearStr);
    }
    if (dateParts.length) parts.push(dateParts.join(' '));
  }
  var wantTime = timeStyle || opts.hour || opts.minute ||
                 opts.second;
  if (wantTime) {
    var hour12 = opts.hour12;
    if (hour12 === undefined) hour12 = locale === 'en-US';
    var h = hour, ampm = '';
    if (hour12) {
      ampm = hour < 12 ? ' AM' : ' PM';
      h = hour % 12;
      if (h === 0) h = 12;
    }
    var hStr = (opts.hour === '2-digit' || timeStyle)
      ? pad2(h) : String(h);
    var t = hStr + ':' + pad2(minute);
    if (opts.second || timeStyle === 'medium' ||
        timeStyle === 'long' || timeStyle === 'full') {
      t += ':' + pad2(second);
    }
    parts.push(t + ampm);
  }
  return parts.join(', ');
}
function DateTimeFormat(locales, options) {
  if (!(this instanceof DateTimeFormat)) {
    return new DateTimeFormat(locales, options);
  }
  this._locale = localeOf(locales);
  this._options = options || {};
  var self = this;
  this.format = function (date) {
    return formatDate(date === undefined ? new Date() : date,
                      self._locale, self._options);
  };
}
DateTimeFormat.prototype.formatToParts = function (date) {
  return [{ type: 'literal', value: this.format(date) }];
};
DateTimeFormat.prototype.resolvedOptions = function () {
  return { locale: this._locale, calendar: 'gregory',
           numberingSystem: 'latn',
           timeZone: this._options.timeZone || 'UTC' };
};
DateTimeFormat.supportedLocalesOf = NumberFormat.supportedLocalesOf;

function Collator(locales, options) {
  if (!(this instanceof Collator)) return new Collator(locales, options);
  this._locale = localeOf(locales);
  this._options = options || {};
  var self = this;
  this.compare = function (a, b) {
    a = String(a); b = String(b);
    if (self._options.sensitivity === 'base' ||
        self._options.sensitivity === 'accent') {
      a = a.toLowerCase(); b = b.toLowerCase();
    }
    if (self._options.numeric) {
      var na = parseFloat(a), nb = parseFloat(b);
      if (!isNaN(na) && !isNaN(nb) && na !== nb) {
        return na < nb ? -1 : 1;
      }
    }
    return a < b ? -1 : a > b ? 1 : 0;
  };
}
Collator.prototype.resolvedOptions = function () {
  return { locale: this._locale, usage: 'sort',
           sensitivity: this._options.sensitivity || 'variant',
           numeric: !!this._options.numeric };
};
Collator.supportedLocalesOf = NumberFormat.supportedLocalesOf;

function PluralRules(locales, options) {
  if (!(this instanceof PluralRules)) {
    return new PluralRules(locales, options);
  }
  this._locale = localeOf(locales);
  this._options = options || {};
}
PluralRules.prototype.select = function (n) {
  if (this._options.type === 'ordinal') {
    var v = Math.abs(n) % 100;
    if (v >= 11 && v <= 13) return 'other';
    switch (Math.abs(n) % 10) {
      case 1: return 'one';
      case 2: return 'two';
      case 3: return 'few';
      default: return 'other';
    }
  }
  return n === 1 ? 'one' : 'other';
};
PluralRules.prototype.resolvedOptions = function () {
  return { locale: this._locale,
           type: this._options.type || 'cardinal',
           pluralCategories: ['one', 'other'] };
};
PluralRules.supportedLocalesOf = NumberFormat.supportedLocalesOf;

function ListFormat(locales, options) {
  if (!(this instanceof ListFormat)) {
    return new ListFormat(locales, options);
  }
  this._locale = localeOf(locales);
  this._options = options || {};
}
ListFormat.prototype.format = function (list) {
  var items = [];
  list.forEach(function (x) { items.push(String(x)); });
  if (items.length === 0) return '';
  if (items.length === 1) return items[0];
  var conj = this._options.type === 'disjunction' ? ' or ' : ' and ';
  if (items.length === 2) return items[0] + conj + items[1];
  return items.slice(0, -1).join(', ') + ',' + conj +
         items[items.length - 1];
};
ListFormat.prototype.formatToParts = function (list) {
  return [{ type: 'literal', value: this.format(list) }];
};
ListFormat.prototype.resolvedOptions = function () {
  return { locale: this._locale, type: 'conjunction',
           style: 'long' };
};
ListFormat.supportedLocalesOf = NumberFormat.supportedLocalesOf;

function RelativeTimeFormat(locales, options) {
  if (!(this instanceof RelativeTimeFormat)) {
    return new RelativeTimeFormat(locales, options);
  }
  this._locale = localeOf(locales);
  this._options = options || {};
}
RelativeTimeFormat.prototype.format = function (value, unit) {
  unit = String(unit).replace(/s$/, '');
  if (value === 0 && this._options.numeric === 'auto') {
    var auto = { day: 'today', week: 'this week',
                 month: 'this month', year: 'this year',
                 hour: 'this hour', minute: 'this minute',
                 second: 'now' };
    if (auto[unit]) return auto[unit];
  }
  var abs = Math.abs(value);
  var label = abs + ' ' + unit + (abs === 1 ? '' : 's');
  return value < 0 ? label + ' ago' : 'in ' + label;
};
RelativeTimeFormat.prototype.formatToParts = function (v, u) {
  return [{ type: 'literal', value: this.format(v, u) }];
};
RelativeTimeFormat.prototype.resolvedOptions = function () {
  return { locale: this._locale, style: 'long',
           numeric: this._options.numeric || 'always' };
};
RelativeTimeFormat.supportedLocalesOf =
  NumberFormat.supportedLocalesOf;

function Segmenter(locales, options) {
  if (!(this instanceof Segmenter)) {
    return new Segmenter(locales, options);
  }
  this._locale = localeOf(locales);
  this._options = options || {};
}
Segmenter.prototype.segment = function (input) {
  input = String(input);
  var granularity = this._options.granularity || 'grapheme';
  var segments = [];
  if (granularity === 'word') {
    var re = /[A-Za-z0-9]+|[^A-Za-z0-9]+/g, m;
    while ((m = re.exec(input)) !== null) {
      segments.push({ segment: m[0], index: m.index,
                      input: input,
                      isWordLike: /[A-Za-z0-9]/.test(m[0]) });
    }
  } else if (granularity === 'sentence') {
    var parts = input.match(/[^.!?]+[.!?]*\s*/g) || [];
    var idx = 0;
    parts.forEach(function (p) {
      segments.push({ segment: p, index: idx, input: input });
      idx += p.length;
    });
  } else {
    for (var i = 0; i < input.length; i++) {
      segments.push({ segment: input.charAt(i), index: i,
                      input: input });
    }
  }
  segments.containing = function (index) {
    for (var i = 0; i < segments.length; i++) {
      var s = segments[i];
      if (index >= s.index &&
          index < s.index + s.segment.length) return s;
    }
    return undefined;
  };
  return segments;
};
Segmenter.prototype.resolvedOptions = function () {
  return { locale: this._locale,
           granularity: this._options.granularity || 'grapheme' };
};
Segmenter.supportedLocalesOf = NumberFormat.supportedLocalesOf;

function DisplayNames(locales, options) {
  if (!(this instanceof DisplayNames)) {
    return new DisplayNames(locales, options);
  }
  this._locale = localeOf(locales);
  this._options = options || {};
}
DisplayNames.prototype.of = function (code) {
  var type = this._options.type || 'language';
  if (type === 'currency') return CURRENCY[code] || code;
  if (type === 'calendar') return code === 'gregory'
    ? 'Gregorian Calendar' : code;
  var langs = { en: 'English', fr: 'French', de: 'German',
    es: 'Spanish', it: 'Italian', pt: 'Portuguese',
    nl: 'Dutch', sv: 'Swedish', ja: 'Japanese',
    zh: 'Chinese', ko: 'Korean', ru: 'Russian',
    ar: 'Arabic', hi: 'Hindi', cy: 'Welsh' };
  var regions = { GB: 'United Kingdom', US: 'United States',
    FR: 'France', DE: 'Germany', ES: 'Spain', IT: 'Italy',
    JP: 'Japan', CN: 'China', AU: 'Australia',
    CA: 'Canada', IE: 'Ireland', NZ: 'New Zealand' };
  if (type === 'region') return regions[code] || code;
  return langs[code] || code;
};
DisplayNames.prototype.resolvedOptions = function () {
  return { locale: this._locale,
           type: this._options.type || 'language' };
};
DisplayNames.supportedLocalesOf = NumberFormat.supportedLocalesOf;

var Intl = {
  NumberFormat: NumberFormat,
  DateTimeFormat: DateTimeFormat,
  Collator: Collator,
  PluralRules: PluralRules,
  ListFormat: ListFormat,
  RelativeTimeFormat: RelativeTimeFormat,
  Segmenter: Segmenter,
  DisplayNames: DisplayNames,
  getCanonicalLocales: function (locales) {
    if (locales === undefined) return [];
    var list = Array.isArray(locales) ? locales : [locales];
    return list.map(function (l) {
      var parts = String(l).replace(/_/g, '-').split('-');
      return parts.map(function (p, i) {
        if (i === 0) return p.toLowerCase();
        if (p.length === 2) return p.toUpperCase();
        if (p.length === 4) {
          return p.charAt(0).toUpperCase() +
                 p.slice(1).toLowerCase();
        }
        return p;
      }).join('-');
    });
  },
  supportedValuesOf: function (key) {
    switch (key) {
      case 'calendar': return ['gregory'];
      case 'collation': return ['default'];
      case 'currency': return Object.keys(CURRENCY);
      case 'numberingSystem': return ['latn'];
      case 'timeZone': return ['UTC'];
      case 'unit': return ['meter', 'kilogram', 'second',
        'celsius', 'liter', 'byte', 'percent'];
      default:
        throw new RangeError('Invalid key: ' + key);
    }
  }
};
def('Intl', Intl);

// ---------------- Temporal ----------------
// Civil-date algorithms (Howard Hinnant's days_from_civil).
function daysFromCivil(y, m, d) {
  y -= m <= 2 ? 1 : 0;
  var era = Math.floor((y >= 0 ? y : y - 399) / 400);
  var yoe = y - era * 400;
  var mp = (m + 9) % 12;
  var doy = Math.floor((153 * mp + 2) / 5) + d - 1;
  var doe = yoe * 365 + Math.floor(yoe / 4) -
            Math.floor(yoe / 100) + doy;
  return era * 146097 + doe - 719468;
}
function civilFromDays(z) {
  z += 719468;
  var era = Math.floor((z >= 0 ? z : z - 146096) / 146097);
  var doe = z - era * 146097;
  var yoe = Math.floor((doe - Math.floor(doe / 1460) +
    Math.floor(doe / 36524) - Math.floor(doe / 146096)) / 365);
  var y = yoe + era * 400;
  var doy = doe - (365 * yoe + Math.floor(yoe / 4) -
                   Math.floor(yoe / 100));
  var mp = Math.floor((5 * doy + 2) / 153);
  var d = doy - Math.floor((153 * mp + 2) / 5) + 1;
  var m = mp + (mp < 10 ? 3 : -9);
  return [y + (m <= 2 ? 1 : 0), m, d];
}
function isLeap(y) {
  return (y % 4 === 0 && y % 100 !== 0) || y % 400 === 0;
}
function daysInMonth(y, m) {
  return [31, isLeap(y) ? 29 : 28, 31, 30, 31, 30, 31, 31,
          30, 31, 30, 31][m - 1];
}
function checkDate(y, m, d) {
  if (m < 1 || m > 12 || d < 1 || d > daysInMonth(y, m)) {
    throw new RangeError('Invalid date: ' + y + '-' + m + '-' + d);
  }
}
function parseISODate(s) {
  var m = /^([+-]?\d{4,6})-(\d{2})-(\d{2})/.exec(s);
  if (!m) throw new RangeError('Invalid ISO date: ' + s);
  return [parseInt(m[1], 10), parseInt(m[2], 10),
          parseInt(m[3], 10)];
}
function parseISOTime(s) {
  var m = /(\d{2}):(\d{2})(?::(\d{2})(?:\.(\d{1,9}))?)?/
    .exec(s);
  if (!m) return [0, 0, 0, 0, 0, 0];
  var frac = (m[4] || '') + '000000000';
  return [parseInt(m[1], 10), parseInt(m[2], 10),
          parseInt(m[3] || '0', 10),
          parseInt(frac.slice(0, 3), 10),
          parseInt(frac.slice(3, 6), 10),
          parseInt(frac.slice(6, 9), 10)];
}
function fmtDate(y, m, d) {
  var ys = y < 0 || y > 9999
    ? (y < 0 ? '-' : '+') +
      ('000000' + Math.abs(y)).slice(-6)
    : ('0000' + y).slice(-4);
  return ys + '-' + pad2(m) + '-' + pad2(d);
}
function fmtTime(h, mi, s, ms, us, ns) {
  var out = pad2(h) + ':' + pad2(mi) + ':' + pad2(s);
  var frac = '';
  if (ms || us || ns) {
    frac = ('00' + ms).slice(-3) + ('00' + us).slice(-3) +
           ('00' + ns).slice(-3);
    frac = frac.replace(/0+$/, '');
  }
  return frac ? out + '.' + frac : out;
}
function Duration(years, months, weeks, days, hours, minutes,
                  seconds, milliseconds, microseconds,
                  nanoseconds) {
  if (!(this instanceof Duration)) {
    throw new TypeError("Constructor Duration requires 'new'");
  }
  var vals = [years, months, weeks, days, hours, minutes,
              seconds, milliseconds, microseconds, nanoseconds];
  var sign = 0;
  for (var i = 0; i < vals.length; i++) {
    var v = vals[i] === undefined ? 0 : Number(vals[i]);
    if (!isFinite(v) || Math.floor(v) !== v) {
      throw new RangeError('Duration fields must be integers');
    }
    if (v !== 0) {
      var s = v > 0 ? 1 : -1;
      if (sign !== 0 && sign !== s) {
        throw new RangeError(
          'Duration fields must not have mixed signs');
      }
      sign = s;
    }
    vals[i] = v;
  }
  this.years = vals[0]; this.months = vals[1];
  this.weeks = vals[2]; this.days = vals[3];
  this.hours = vals[4]; this.minutes = vals[5];
  this.seconds = vals[6]; this.milliseconds = vals[7];
  this.microseconds = vals[8]; this.nanoseconds = vals[9];
  this.sign = sign;
  this.blank = sign === 0;
}
Duration.from = function (item) {
  if (item instanceof Duration) return item;
  if (typeof item === 'string') {
    var m = /^([+-])?P(?:(\d+)Y)?(?:(\d+)M)?(?:(\d+)W)?(?:(\d+)D)?(?:T(?:(\d+)H)?(?:(\d+)M)?(?:(\d+)(?:\.(\d{1,9}))?S)?)?$/
      .exec(item);
    if (!m) throw new RangeError('Invalid duration: ' + item);
    var sign = m[1] === '-' ? -1 : 1;
    var frac = ((m[9] || '') + '000000000');
    return new Duration(
      sign * (+(m[2] || 0)), sign * (+(m[3] || 0)),
      sign * (+(m[4] || 0)), sign * (+(m[5] || 0)),
      sign * (+(m[6] || 0)), sign * (+(m[7] || 0)),
      sign * (+(m[8] || 0)),
      sign * parseInt(frac.slice(0, 3), 10),
      sign * parseInt(frac.slice(3, 6), 10),
      sign * parseInt(frac.slice(6, 9), 10));
  }
  item = item || {};
  return new Duration(item.years, item.months, item.weeks,
    item.days, item.hours, item.minutes, item.seconds,
    item.milliseconds, item.microseconds, item.nanoseconds);
};
Duration.prototype.toString = function () {
  if (this.blank) return 'PT0S';
  var out = (this.sign < 0 ? '-P' : 'P');
  var a = Math.abs;
  if (this.years) out += a(this.years) + 'Y';
  if (this.months) out += a(this.months) + 'M';
  if (this.weeks) out += a(this.weeks) + 'W';
  if (this.days) out += a(this.days) + 'D';
  var time = '';
  if (this.hours) time += a(this.hours) + 'H';
  if (this.minutes) time += a(this.minutes) + 'M';
  var sec = a(this.seconds);
  var frac = '';
  if (this.milliseconds || this.microseconds ||
      this.nanoseconds) {
    frac = ('00' + a(this.milliseconds)).slice(-3) +
           ('00' + a(this.microseconds)).slice(-3) +
           ('00' + a(this.nanoseconds)).slice(-3);
    frac = frac.replace(/0+$/, '');
  }
  if (sec || frac) time += sec + (frac ? '.' + frac : '') + 'S';
  if (time) out += 'T' + time;
  return out;
};
Duration.prototype.negated = function () {
  return new Duration(-this.years, -this.months, -this.weeks,
    -this.days, -this.hours, -this.minutes, -this.seconds,
    -this.milliseconds, -this.microseconds,
    -this.nanoseconds);
};
Duration.prototype.abs = function () {
  return this.sign < 0 ? this.negated() : this;
};
Duration.prototype.with = function (fields) {
  var d = { years: this.years, months: this.months,
    weeks: this.weeks, days: this.days, hours: this.hours,
    minutes: this.minutes, seconds: this.seconds,
    milliseconds: this.milliseconds,
    microseconds: this.microseconds,
    nanoseconds: this.nanoseconds };
  for (var k in fields) d[k] = fields[k];
  return Duration.from(d);
};
Duration.prototype.total = function (options) {
  var unit = typeof options === 'string'
    ? options : (options && options.unit);
  var ns = (((((this.hours * 60 + this.minutes) * 60 +
    this.seconds) * 1000 + this.milliseconds) * 1000 +
    this.microseconds) * 1000 + this.nanoseconds);
  var days = this.days + this.weeks * 7;
  if (this.years || this.months) {
    throw new RangeError(
      'total() of calendar units needs a relativeTo date');
  }
  switch (unit) {
    case 'day': return days + ns / 86400000000000;
    case 'hour': return days * 24 + ns / 3600000000000;
    case 'minute': return days * 1440 + ns / 60000000000;
    case 'second': return days * 86400 + ns / 1000000000;
    case 'millisecond':
      return days * 86400000 + ns / 1000000;
    case 'microsecond':
      return days * 86400000000 + ns / 1000;
    case 'nanosecond': return days * 86400000000000 + ns;
    default:
      throw new RangeError('Invalid unit: ' + unit);
  }
};
Duration.compare = function (a, b) {
  a = Duration.from(a); b = Duration.from(b);
  var ta = a.total('nanosecond'), tb = b.total('nanosecond');
  return ta < tb ? -1 : ta > tb ? 1 : 0;
};

function addDurationToDate(y, m, d, dur) {
  y += dur.years;
  m += dur.months;
  while (m > 12) { m -= 12; y++; }
  while (m < 1) { m += 12; y--; }
  d = Math.min(d, daysInMonth(y, m));
  var days = daysFromCivil(y, m, d) + dur.weeks * 7 + dur.days;
  return civilFromDays(days);
}
function PlainDate(year, month, day) {
  if (!(this instanceof PlainDate)) {
    throw new TypeError("Constructor PlainDate requires 'new'");
  }
  year = Number(year); month = Number(month); day = Number(day);
  checkDate(year, month, day);
  this.year = year; this.month = month; this.day = day;
  this.calendarId = 'iso8601';
  this.era = undefined; this.eraYear = undefined;
}
Object.defineProperties(PlainDate.prototype, {
  monthCode: { get: function () {
    return 'M' + pad2(this.month); } },
  dayOfWeek: { get: function () {
    var days = daysFromCivil(this.year, this.month, this.day);
    return ((days + 3) % 7 + 7) % 7 + 1; } },
  dayOfYear: { get: function () {
    return daysFromCivil(this.year, this.month, this.day) -
           daysFromCivil(this.year, 1, 1) + 1; } },
  weekOfYear: { get: function () {
    var dow = this.dayOfWeek;
    var thursday = this.add({ days: 4 - dow });
    var jan1 = new PlainDate(thursday.year, 1, 1);
    return Math.floor((thursday.dayOfYear - 1) / 7) + 1 +
      (jan1.dayOfWeek > 4 ? 0 : 0); } },
  yearOfWeek: { get: function () {
    return this.add({ days: 4 - this.dayOfWeek }).year; } },
  daysInWeek: { get: function () { return 7; } },
  daysInMonth: { get: function () {
    return daysInMonth(this.year, this.month); } },
  daysInYear: { get: function () {
    return isLeap(this.year) ? 366 : 365; } },
  monthsInYear: { get: function () { return 12; } },
  inLeapYear: { get: function () { return isLeap(this.year); } }
});
PlainDate.from = function (item) {
  if (item instanceof PlainDate) return item;
  if (typeof item === 'string') {
    var p = parseISODate(item);
    return new PlainDate(p[0], p[1], p[2]);
  }
  item = item || {};
  return new PlainDate(item.year, item.month, item.day);
};
PlainDate.compare = function (a, b) {
  a = PlainDate.from(a); b = PlainDate.from(b);
  var da = daysFromCivil(a.year, a.month, a.day);
  var db = daysFromCivil(b.year, b.month, b.day);
  return da < db ? -1 : da > db ? 1 : 0;
};
PlainDate.prototype.toString = function () {
  return fmtDate(this.year, this.month, this.day);
};
PlainDate.prototype.toJSON = PlainDate.prototype.toString;
PlainDate.prototype.valueOf = function () {
  throw new TypeError(
    'Cannot convert PlainDate to a primitive value');
};
PlainDate.prototype.equals = function (other) {
  return PlainDate.compare(this, other) === 0;
};
PlainDate.prototype.add = function (duration) {
  var dur = Duration.from(duration);
  var p = addDurationToDate(this.year, this.month, this.day, dur);
  return new PlainDate(p[0], p[1], p[2]);
};
PlainDate.prototype.subtract = function (duration) {
  return this.add(Duration.from(duration).negated());
};
PlainDate.prototype.with = function (fields) {
  return new PlainDate(
    fields.year !== undefined ? fields.year : this.year,
    fields.month !== undefined ? fields.month : this.month,
    fields.day !== undefined ? fields.day : this.day);
};
PlainDate.prototype.until = function (other, options) {
  other = PlainDate.from(other);
  var unit = (options && options.largestUnit) || 'day';
  var sign = PlainDate.compare(other, this) < 0 ? -1 : 1;
  var from = sign > 0 ? this : other;
  var to = sign > 0 ? other : this;
  var years = 0, months = 0;
  if (unit === 'year' || unit === 'month') {
    if (unit === 'year') {
      while (PlainDate.compare(
          from.add({ years: years + 1 }), to) <= 0) years++;
    }
    while (PlainDate.compare(
        from.add({ years: years, months: months + 1 }),
        to) <= 0) months++;
  }
  var base = from.add({ years: years, months: months });
  var days = daysFromCivil(to.year, to.month, to.day) -
             daysFromCivil(base.year, base.month, base.day);
  var weeks = 0;
  if (unit === 'week') {
    weeks = Math.floor(days / 7);
    days -= weeks * 7;
  }
  return new Duration(sign * years, sign * months,
    sign * weeks, sign * days);
};
PlainDate.prototype.since = function (other, options) {
  return PlainDate.from(other).until(this, options);
};
PlainDate.prototype.toPlainDateTime = function (time) {
  var t = time ? PlainTime.from(time) : new PlainTime(0, 0, 0);
  return new PlainDateTime(this.year, this.month, this.day,
    t.hour, t.minute, t.second, t.millisecond,
    t.microsecond, t.nanosecond);
};
PlainDate.prototype.toZonedDateTime = function (options) {
  var tz = typeof options === 'string' ? options
    : (options && options.timeZone) || 'UTC';
  return ZonedDateTime.from(
    this.toString() + 'T00:00:00[' + tz + ']');
};

function PlainTime(hour, minute, second, millisecond,
                   microsecond, nanosecond) {
  if (!(this instanceof PlainTime)) {
    throw new TypeError("Constructor PlainTime requires 'new'");
  }
  this.hour = hour || 0; this.minute = minute || 0;
  this.second = second || 0;
  this.millisecond = millisecond || 0;
  this.microsecond = microsecond || 0;
  this.nanosecond = nanosecond || 0;
  if (this.hour > 23 || this.minute > 59 || this.second > 59 ||
      this.hour < 0 || this.minute < 0 || this.second < 0) {
    throw new RangeError('Invalid time');
  }
}
PlainTime.from = function (item) {
  if (item instanceof PlainTime) return item;
  if (typeof item === 'string') {
