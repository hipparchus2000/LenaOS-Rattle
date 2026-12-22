    var t = parseISOTime(item);
    return new PlainTime(t[0], t[1], t[2], t[3], t[4], t[5]);
  }
  item = item || {};
  return new PlainTime(item.hour, item.minute, item.second,
    item.millisecond, item.microsecond, item.nanosecond);
};
PlainTime.compare = function (a, b) {
  a = PlainTime.from(a); b = PlainTime.from(b);
  var fields = ['hour', 'minute', 'second', 'millisecond',
                'microsecond', 'nanosecond'];
  for (var i = 0; i < fields.length; i++) {
    if (a[fields[i]] !== b[fields[i]]) {
      return a[fields[i]] < b[fields[i]] ? -1 : 1;
    }
  }
  return 0;
};
PlainTime.prototype.toString = function () {
  return fmtTime(this.hour, this.minute, this.second,
    this.millisecond, this.microsecond, this.nanosecond);
};
PlainTime.prototype.toJSON = PlainTime.prototype.toString;
PlainTime.prototype.valueOf = function () {
  throw new TypeError(
    'Cannot convert PlainTime to a primitive value');
};
PlainTime.prototype.equals = function (other) {
  return PlainTime.compare(this, other) === 0;
};
function timeToNs(t) {
  return (((((t.hour * 60 + t.minute) * 60 + t.second) * 1000 +
    t.millisecond) * 1000 + t.microsecond) * 1000 +
    t.nanosecond);
}
function nsToTime(ns) {
  var day = 86400000000000;
  ns = ((ns % day) + day) % day;
  var h = Math.floor(ns / 3600000000000); ns -= h * 3600000000000;
  var mi = Math.floor(ns / 60000000000); ns -= mi * 60000000000;
  var s = Math.floor(ns / 1000000000); ns -= s * 1000000000;
  var ms = Math.floor(ns / 1000000); ns -= ms * 1000000;
  var us = Math.floor(ns / 1000); ns -= us * 1000;
  return new PlainTime(h, mi, s, ms, us, ns);
}
PlainTime.prototype.add = function (duration) {
  var dur = Duration.from(duration);
  return nsToTime(timeToNs(this) + dur.total('nanosecond') -
    (dur.days + dur.weeks * 7) * 86400000000000);
};
PlainTime.prototype.subtract = function (duration) {
  return this.add(Duration.from(duration).negated());
};
PlainTime.prototype.with = function (fields) {
  var t = { hour: this.hour, minute: this.minute,
    second: this.second, millisecond: this.millisecond,
    microsecond: this.microsecond,
    nanosecond: this.nanosecond };
  for (var k in fields) t[k] = fields[k];
  return PlainTime.from(t);
};
PlainTime.prototype.until = function (other) {
  other = PlainTime.from(other);
  var diff = timeToNs(other) - timeToNs(this);
  var sign = diff < 0 ? -1 : 1;
  diff = Math.abs(diff);
  var h = Math.floor(diff / 3600000000000);
  diff -= h * 3600000000000;
  var mi = Math.floor(diff / 60000000000);
  diff -= mi * 60000000000;
  var s = Math.floor(diff / 1000000000);
  diff -= s * 1000000000;
  var ms = Math.floor(diff / 1000000);
  diff -= ms * 1000000;
  var us = Math.floor(diff / 1000);
  var ns = diff - us * 1000;
  return new Duration(0, 0, 0, 0, sign * h, sign * mi,
    sign * s, sign * ms, sign * us, sign * ns);
};
PlainTime.prototype.since = function (other) {
  return PlainTime.from(other).until(this);
};

function PlainDateTime(year, month, day, hour, minute, second,
                       millisecond, microsecond, nanosecond) {
  if (!(this instanceof PlainDateTime)) {
    throw new TypeError(
      "Constructor PlainDateTime requires 'new'");
  }
  checkDate(year, month, day);
  this.year = year; this.month = month; this.day = day;
  this.hour = hour || 0; this.minute = minute || 0;
  this.second = second || 0;
  this.millisecond = millisecond || 0;
  this.microsecond = microsecond || 0;
  this.nanosecond = nanosecond || 0;
  this.calendarId = 'iso8601';
}
Object.defineProperties(PlainDateTime.prototype, {
  dayOfWeek: { get: function () {
    return this.toPlainDate().dayOfWeek; } },
  dayOfYear: { get: function () {
    return this.toPlainDate().dayOfYear; } },
  daysInMonth: { get: function () {
    return daysInMonth(this.year, this.month); } },
  daysInYear: { get: function () {
    return isLeap(this.year) ? 366 : 365; } },
  inLeapYear: { get: function () { return isLeap(this.year); } },
  monthCode: { get: function () {
    return 'M' + pad2(this.month); } }
});
PlainDateTime.from = function (item) {
  if (item instanceof PlainDateTime) return item;
  if (typeof item === 'string') {
    var p = parseISODate(item);
    var t = parseISOTime(item.slice(10));
    return new PlainDateTime(p[0], p[1], p[2], t[0], t[1],
      t[2], t[3], t[4], t[5]);
  }
  item = item || {};
  return new PlainDateTime(item.year, item.month, item.day,
    item.hour, item.minute, item.second, item.millisecond,
    item.microsecond, item.nanosecond);
};
PlainDateTime.compare = function (a, b) {
  a = PlainDateTime.from(a); b = PlainDateTime.from(b);
  var c = PlainDate.compare(a.toPlainDate(), b.toPlainDate());
  return c !== 0 ? c
    : PlainTime.compare(a.toPlainTime(), b.toPlainTime());
};
PlainDateTime.prototype.toPlainDate = function () {
  return new PlainDate(this.year, this.month, this.day);
};
PlainDateTime.prototype.toPlainTime = function () {
  return new PlainTime(this.hour, this.minute, this.second,
    this.millisecond, this.microsecond, this.nanosecond);
};
PlainDateTime.prototype.toString = function () {
  return fmtDate(this.year, this.month, this.day) + 'T' +
    fmtTime(this.hour, this.minute, this.second,
      this.millisecond, this.microsecond, this.nanosecond);
};
PlainDateTime.prototype.toJSON = PlainDateTime.prototype.toString;
PlainDateTime.prototype.valueOf = function () {
  throw new TypeError(
    'Cannot convert PlainDateTime to a primitive value');
};
PlainDateTime.prototype.equals = function (other) {
  return PlainDateTime.compare(this, other) === 0;
};
PlainDateTime.prototype.add = function (duration) {
  var dur = Duration.from(duration);
  var p = addDurationToDate(this.year, this.month, this.day, dur);
  var ns = timeToNs(this.toPlainTime()) +
    (dur.hours * 3600 + dur.minutes * 60 + dur.seconds) *
      1000000000 +
    (dur.milliseconds * 1000 + dur.microseconds) * 1000 +
    dur.nanoseconds;
  var dayNs = 86400000000000;
  var extraDays = Math.floor(ns / dayNs);
  ns -= extraDays * dayNs;
  var date = civilFromDays(
    daysFromCivil(p[0], p[1], p[2]) + extraDays);
  var t = nsToTime(ns);
  return new PlainDateTime(date[0], date[1], date[2], t.hour,
    t.minute, t.second, t.millisecond, t.microsecond,
    t.nanosecond);
};
PlainDateTime.prototype.subtract = function (duration) {
  return this.add(Duration.from(duration).negated());
};
PlainDateTime.prototype.with = function (fields) {
  var o = { year: this.year, month: this.month, day: this.day,
    hour: this.hour, minute: this.minute, second: this.second,
    millisecond: this.millisecond,
    microsecond: this.microsecond,
    nanosecond: this.nanosecond };
  for (var k in fields) o[k] = fields[k];
  return PlainDateTime.from(o);
};
PlainDateTime.prototype.until = function (other, options) {
  other = PlainDateTime.from(other);
  var unit = (options && options.largestUnit) || 'day';
  if (unit === 'year' || unit === 'month' || unit === 'week' ||
      unit === 'day') {
    var dateDur = this.toPlainDate().until(
      other.toPlainDate(), options);
    var timeDiff = timeToNs(other.toPlainTime()) -
                   timeToNs(this.toPlainTime());
    var days = dateDur.days + dateDur.weeks * 7;
    if (dateDur.sign > 0 && timeDiff < 0) {
      days -= 1; timeDiff += 86400000000000;
    } else if (dateDur.sign < 0 && timeDiff > 0) {
      days += 1; timeDiff -= 86400000000000;
    }
    var sign = timeDiff < 0 ? -1 : 1;
    var td = new PlainTime(0, 0, 0).until(nsToTime(
      Math.abs(timeDiff)));
    return new Duration(dateDur.years, dateDur.months,
      unit === 'week' ? Math.floor(days / 7) : 0,
      unit === 'week' ? days % 7 : days,
      sign * td.hours, sign * td.minutes, sign * td.seconds,
      sign * td.milliseconds, sign * td.microseconds,
      sign * td.nanoseconds);
  }
  var totalNs = (daysFromCivil(other.year, other.month,
      other.day) - daysFromCivil(this.year, this.month,
      this.day)) * 86400000000000 +
    timeToNs(other.toPlainTime()) -
    timeToNs(this.toPlainTime());
  var sign2 = totalNs < 0 ? -1 : 1;
  var abs = Math.abs(totalNs);
  var h = Math.floor(abs / 3600000000000);
  abs -= h * 3600000000000;
  var mi = Math.floor(abs / 60000000000);
  abs -= mi * 60000000000;
  var s = Math.floor(abs / 1000000000);
  abs -= s * 1000000000;
  var ms = Math.floor(abs / 1000000);
  abs -= ms * 1000000;
  var us = Math.floor(abs / 1000);
  var ns = abs - us * 1000;
  return new Duration(0, 0, 0, 0, sign2 * h, sign2 * mi,
    sign2 * s, sign2 * ms, sign2 * us, sign2 * ns);
};
PlainDateTime.prototype.since = function (other, options) {
  return PlainDateTime.from(other).until(this, options);
};
PlainDateTime.prototype.toZonedDateTime = function (tz) {
  tz = typeof tz === 'string' ? tz
    : (tz && tz.timeZone) || 'UTC';
  return ZonedDateTime.from(this.toString() + '[' + tz + ']');
};

function Instant(epochMilliseconds) {
  if (!(this instanceof Instant)) {
    throw new TypeError("Constructor Instant requires 'new'");
  }
  this._ms = Number(epochMilliseconds);
}
Object.defineProperties(Instant.prototype, {
  epochMilliseconds: { get: function () { return this._ms; } },
  epochSeconds: { get: function () {
    return Math.floor(this._ms / 1000); } },
  epochNanoseconds: { get: function () {
    return this._ms * 1000000; } },
  epochMicroseconds: { get: function () {
    return this._ms * 1000; } }
});
Instant.from = function (item) {
  if (item instanceof Instant) return item;
  if (typeof item === 'string') {
    var ms = Date.parse(item);
    if (isNaN(ms)) {
      throw new RangeError('Invalid instant: ' + item);
    }
    return new Instant(ms);
  }
  throw new TypeError('Invalid Instant');
};
Instant.fromEpochMilliseconds = function (ms) {
  return new Instant(ms);
};
Instant.fromEpochSeconds = function (s) {
  return new Instant(s * 1000);
};
Instant.fromEpochNanoseconds = function (ns) {
  return new Instant(Math.floor(Number(ns) / 1000000));
};
Instant.fromEpochMicroseconds = function (us) {
  return new Instant(Math.floor(Number(us) / 1000));
};
Instant.compare = function (a, b) {
  a = Instant.from(a); b = Instant.from(b);
  return a._ms < b._ms ? -1 : a._ms > b._ms ? 1 : 0;
};
Instant.prototype.toString = function () {
  return new Date(this._ms).toISOString();
};
Instant.prototype.toJSON = Instant.prototype.toString;
Instant.prototype.valueOf = function () {
  throw new TypeError(
    'Cannot convert Instant to a primitive value');
};
Instant.prototype.equals = function (other) {
  return Instant.compare(this, other) === 0;
};
Instant.prototype.add = function (duration) {
  var dur = Duration.from(duration);
  if (dur.years || dur.months || dur.weeks) {
    throw new RangeError(
      'Instant arithmetic cannot use calendar units');
  }
  return new Instant(this._ms +
    dur.total('millisecond'));
};
Instant.prototype.subtract = function (duration) {
  return this.add(Duration.from(duration).negated());
};
Instant.prototype.until = function (other) {
  other = Instant.from(other);
  var diff = other._ms - this._ms;
  var sign = diff < 0 ? -1 : 1;
  diff = Math.abs(diff);
  var h = Math.floor(diff / 3600000); diff -= h * 3600000;
  var mi = Math.floor(diff / 60000); diff -= mi * 60000;
  var s = Math.floor(diff / 1000); diff -= s * 1000;
  return new Duration(0, 0, 0, 0, sign * h, sign * mi,
    sign * s, sign * diff);
};
Instant.prototype.since = function (other) {
  return Instant.from(other).until(this);
};
Instant.prototype.toZonedDateTimeISO = function (tz) {
  tz = tz || 'UTC';
  var offset = zoneOffsetMinutes(tz);
  var local = new Date(this._ms + offset * 60000);
  return new ZonedDateTime(this._ms, tz);
};

function zoneOffsetMinutes(tz) {
  if (tz === 'UTC' || tz === 'Etc/UTC' || tz === 'Z') return 0;
  var m = /^([+-])(\d{2}):?(\d{2})$/.exec(tz);
  if (m) {
    var v = parseInt(m[2], 10) * 60 + parseInt(m[3], 10);
    return m[1] === '-' ? -v : v;
  }
  throw new RangeError(
    'Named time zone not supported (UTC/fixed offset only): ' +
    tz);
}
function ZonedDateTime(epochMilliseconds, timeZone) {
  if (!(this instanceof ZonedDateTime)) {
    throw new TypeError(
      "Constructor ZonedDateTime requires 'new'");
  }
  this._ms = Number(epochMilliseconds);
  this.timeZoneId = timeZone || 'UTC';
  this.calendarId = 'iso8601';
  var offset = zoneOffsetMinutes(this.timeZoneId);
  var local = new Date(this._ms + offset * 60000);
  this.year = local.getUTCFullYear();
  this.month = local.getUTCMonth() + 1;
  this.day = local.getUTCDate();
  this.hour = local.getUTCHours();
  this.minute = local.getUTCMinutes();
  this.second = local.getUTCSeconds();
  this.millisecond = local.getUTCMilliseconds();
  this.microsecond = 0;
  this.nanosecond = 0;
  this.offsetNanoseconds = offset * 60000000000;
  var sign = offset < 0 ? '-' : '+';
  var ao = Math.abs(offset);
  this.offset = sign + pad2(Math.floor(ao / 60)) + ':' +
                pad2(ao % 60);
}
Object.defineProperties(ZonedDateTime.prototype, {
  epochMilliseconds: { get: function () { return this._ms; } },
  epochNanoseconds: { get: function () {
    return this._ms * 1000000; } },
  dayOfWeek: { get: function () {
    return this.toPlainDate().dayOfWeek; } },
  dayOfYear: { get: function () {
    return this.toPlainDate().dayOfYear; } },
  daysInMonth: { get: function () {
    return daysInMonth(this.year, this.month); } },
  inLeapYear: { get: function () { return isLeap(this.year); } },
  monthCode: { get: function () {
    return 'M' + pad2(this.month); } }
});
ZonedDateTime.from = function (item) {
  if (item instanceof ZonedDateTime) return item;
  if (typeof item === 'string') {
    var tzMatch = /\[([^\]]+)\]$/.exec(item);
    var tz = tzMatch ? tzMatch[1] : 'UTC';
    var body = tzMatch ? item.slice(0, tzMatch.index) : item;
    var offset = zoneOffsetMinutes(tz);
    var p = parseISODate(body);
    var t = parseISOTime(body.slice(10));
    var utcMs = Date.UTC(p[0], p[1] - 1, p[2], t[0], t[1],
      t[2], t[3]) - offset * 60000;
    return new ZonedDateTime(utcMs, tz);
  }
  item = item || {};
  var tz2 = item.timeZone || 'UTC';
  var offset2 = zoneOffsetMinutes(tz2);
  var ms = Date.UTC(item.year, item.month - 1, item.day,
    item.hour || 0, item.minute || 0, item.second || 0,
    item.millisecond || 0) - offset2 * 60000;
  return new ZonedDateTime(ms, tz2);
};
ZonedDateTime.compare = function (a, b) {
  a = ZonedDateTime.from(a); b = ZonedDateTime.from(b);
  return a._ms < b._ms ? -1 : a._ms > b._ms ? 1 : 0;
};
ZonedDateTime.prototype.toPlainDate = function () {
  return new PlainDate(this.year, this.month, this.day);
};
ZonedDateTime.prototype.toPlainTime = function () {
  return new PlainTime(this.hour, this.minute, this.second,
    this.millisecond, this.microsecond, this.nanosecond);
};
ZonedDateTime.prototype.toPlainDateTime = function () {
  return new PlainDateTime(this.year, this.month, this.day,
    this.hour, this.minute, this.second, this.millisecond,
    this.microsecond, this.nanosecond);
};
ZonedDateTime.prototype.toInstant = function () {
  return new Instant(this._ms);
};
ZonedDateTime.prototype.toString = function () {
  return fmtDate(this.year, this.month, this.day) + 'T' +
    fmtTime(this.hour, this.minute, this.second,
      this.millisecond, this.microsecond, this.nanosecond) +
    this.offset + '[' + this.timeZoneId + ']';
};
ZonedDateTime.prototype.toJSON = ZonedDateTime.prototype.toString;
ZonedDateTime.prototype.valueOf = function () {
  throw new TypeError(
    'Cannot convert ZonedDateTime to a primitive value');
};
ZonedDateTime.prototype.equals = function (other) {
  other = ZonedDateTime.from(other);
  return this._ms === other._ms &&
         this.timeZoneId === other.timeZoneId;
};
ZonedDateTime.prototype.add = function (duration) {
  var dur = Duration.from(duration);
  if (dur.years || dur.months || dur.weeks || dur.days) {
    var pdt = this.toPlainDateTime().add(dur);
    return ZonedDateTime.from(
      pdt.toString() + '[' + this.timeZoneId + ']');
  }
  return new ZonedDateTime(
    this._ms + dur.total('millisecond'), this.timeZoneId);
};
ZonedDateTime.prototype.subtract = function (duration) {
  return this.add(Duration.from(duration).negated());
};
ZonedDateTime.prototype.with = function (fields) {
  var pdt = this.toPlainDateTime().with(fields);
  return ZonedDateTime.from(
    pdt.toString() + '[' + this.timeZoneId + ']');
};
ZonedDateTime.prototype.until = function (other, options) {
  other = ZonedDateTime.from(other);
  return this.toInstant().until(other.toInstant());
};
ZonedDateTime.prototype.since = function (other, options) {
  return ZonedDateTime.from(other).until(this, options);
};
ZonedDateTime.prototype.startOfDay = function () {
  return ZonedDateTime.from(fmtDate(this.year, this.month,
    this.day) + 'T00:00:00[' + this.timeZoneId + ']');
};

var Temporal = {
  PlainDate: PlainDate,
  PlainTime: PlainTime,
  PlainDateTime: PlainDateTime,
  PlainYearMonth: function (year, month) {
    this.year = year; this.month = month;
    this.calendarId = 'iso8601';
  },
  PlainMonthDay: function (month, day) {
    this.month = month; this.day = day;
    this.calendarId = 'iso8601';
  },
  ZonedDateTime: ZonedDateTime,
  Instant: Instant,
  Duration: Duration,
  Now: {
    instant: function () { return new Instant(Date.now()); },
    timeZoneId: function () { return 'UTC'; },
    plainDateTimeISO: function (tz) {
      return new Instant(Date.now())
        .toZonedDateTimeISO(tz || 'UTC').toPlainDateTime();
    },
    plainDateISO: function (tz) {
      return Temporal.Now.plainDateTimeISO(tz).toPlainDate();
    },
    plainTimeISO: function (tz) {
      return Temporal.Now.plainDateTimeISO(tz).toPlainTime();
    },
    zonedDateTimeISO: function (tz) {
      return new Instant(Date.now())
        .toZonedDateTimeISO(tz || 'UTC');
    }
  }
};
Temporal.PlainYearMonth.prototype.toString = function () {
  return fmtDate(this.year, this.month, 1).slice(0, 7);
};
Temporal.PlainYearMonth.from = function (item) {
  if (typeof item === 'string') {
    var p = parseISODate(item + '-01');
    return new Temporal.PlainYearMonth(p[0], p[1]);
  }
  return new Temporal.PlainYearMonth(item.year, item.month);
};
Temporal.PlainMonthDay.prototype.toString = function () {
  return '--' + pad2(this.month) + '-' + pad2(this.day);
};
Temporal.PlainMonthDay.from = function (item) {
  if (typeof item === 'string') {
    var m = /(\d{2})-(\d{2})$/.exec(item);
    return new Temporal.PlainMonthDay(
      parseInt(m[1], 10), parseInt(m[2], 10));
  }
  return new Temporal.PlainMonthDay(item.month, item.day);
};
def('Temporal', Temporal);

// ---------------- IndexedDB ----------------
// In-memory model persisted to localStorage as JSON.
// Requests complete asynchronously (microtask queue via
// setTimeout 0); transactions fire complete after their
// requests drain.
var idbMemory = {};
function idbLoad(name) {
  if (idbMemory[name]) return idbMemory[name];
  var data = null;
  try {
    var raw = localStorage.getItem('__idb__:' + name);
    if (raw) data = JSON.parse(raw);
  } catch (e) { data = null; }
  if (!data) data = { version: 0, stores: {} };
  idbMemory[name] = data;
  return data;
}
function idbSave(name) {
  try {
    localStorage.setItem('__idb__:' + name,
      JSON.stringify(idbMemory[name]));
  } catch (e) { /* quota/unavailable: memory only */ }
}
function idbClone(v) {
  if (v === undefined) return undefined;
  return JSON.parse(JSON.stringify(v));
}
function idbKeyCompare(a, b) {
  if (typeof a === 'number' && typeof b === 'number') {
    return a < b ? -1 : a > b ? 1 : 0;
  }
  a = String(a); b = String(b);
  return a < b ? -1 : a > b ? 1 : 0;
}
function IDBRequest() {
  this.result = undefined;
  this.error = null;
  this.source = null;
  this.transaction = null;
  this.readyState = 'pending';
  this.onsuccess = null;
  this.onerror = null;
  this._listeners = {};
}
IDBRequest.prototype.addEventListener = function (type, fn) {
  (this._listeners[type] = this._listeners[type] || [])
    .push(fn);
};
IDBRequest.prototype.removeEventListener = function (type, fn) {
  var list = this._listeners[type] || [];
  var i = list.indexOf(fn);
  if (i !== -1) list.splice(i, 1);
};
function idbFire(target, type) {
  var event = { type: type, target: target,
                currentTarget: target,
                preventDefault: function () {},
                stopPropagation: function () {} };
  var handler = target['on' + type];
  if (typeof handler === 'function') handler.call(target, event);
  var list = (target._listeners && target._listeners[type]) ||
             [];
  list.slice().forEach(function (fn) {
    fn.call(target, event);
  });
  return event;
}
function idbSucceed(req, result) {
  req.result = result;
  req.readyState = 'done';
  idbFire(req, 'success');
}
function idbFail(req, error) {
  req.error = error;
  req.readyState = 'done';
  idbFire(req, 'error');
}
function domError(name, message) {
  try {
    return new DOMException(message || name, name);
  } catch (e) {
    var err = new Error(message || name);
    err.name = name;
    return err;
  }
}
function IDBKeyRange(lower, upper, lowerOpen, upperOpen) {
  this.lower = lower;
  this.upper = upper;
  this.lowerOpen = !!lowerOpen;
  this.upperOpen = !!upperOpen;
}
IDBKeyRange.only = function (value) {
  return new IDBKeyRange(value, value, false, false);
};
IDBKeyRange.lowerBound = function (lower, open) {
  return new IDBKeyRange(lower, undefined, open, false);
};
IDBKeyRange.upperBound = function (upper, open) {
  return new IDBKeyRange(undefined, upper, false, open);
};
IDBKeyRange.bound = function (lower, upper, lowerOpen,
                              upperOpen) {
  return new IDBKeyRange(lower, upper, lowerOpen, upperOpen);
};
IDBKeyRange.prototype.includes = function (key) {
  if (this.lower !== undefined) {
    var c = idbKeyCompare(key, this.lower);
    if (c < 0 || (c === 0 && this.lowerOpen)) return false;
  }
  if (this.upper !== undefined) {
    var c2 = idbKeyCompare(key, this.upper);
    if (c2 > 0 || (c2 === 0 && this.upperOpen)) return false;
  }
  return true;
};
function idbRangeOf(query) {
  if (query === undefined || query === null) return null;
  if (query instanceof IDBKeyRange) return query;
  return IDBKeyRange.only(query);
}

function IDBObjectStore(db, tx, name) {
  this._db = db;
  this._tx = tx;
  this.name = name;
  var store = db._data.stores[name];
  this.keyPath = store ? store.keyPath : null;
  this.autoIncrement = store ? !!store.autoIncrement : false;
  this.indexNames = store
    ? Object.keys(store.indexes || {}) : [];
  this.transaction = tx;
}
IDBObjectStore.prototype._store = function () {
  return this._db._data.stores[this.name];
};
IDBObjectStore.prototype._request = function (fn) {
  var req = new IDBRequest();
  req.source = this;
  req.transaction = this._tx;
  var tx = this._tx;
  if (tx) tx._pending++;
  setTimeout(function () {
    try {
      idbSucceed(req, fn());
    } catch (e) {
      idbFail(req, e);
    }
    if (tx) tx._requestDone();
  }, 0);
  return req;
};
function idbEntries(store) {
  // records: {key, value}; sorted by key
  return store.records.slice().sort(function (a, b) {
    return idbKeyCompare(a.key, b.key);
  });
}
function idbExtractKey(store, value, key) {
  if (key !== undefined) return key;
  if (store.keyPath) {
    var v = value;
    var parts = String(store.keyPath).split('.');
    for (var i = 0; i < parts.length; i++) {
      if (v == null) break;
      v = v[parts[i]];
    }
    if (v !== undefined) return v;
  }
  if (store.autoIncrement) {
    store.nextKey = (store.nextKey || 1);
    return store.nextKey++;
  }
  throw domError('DataError',
    'No key provided and no key path or auto-increment');
}
function idbPut(store, value, key, noOverwrite) {
  var k = idbExtractKey(store, value, key);
  var existing = -1;
  for (var i = 0; i < store.records.length; i++) {
    if (idbKeyCompare(store.records[i].key, k) === 0) {
      existing = i;
      break;
    }
  }
  if (existing !== -1 && noOverwrite) {
    throw domError('ConstraintError', 'Key already exists');
  }
  var stored = idbClone(value);
  if (store.keyPath && stored !== null &&
      typeof stored === 'object' &&
      stored[store.keyPath] === undefined) {
    stored[store.keyPath] = k;
  }
  var record = { key: k, value: stored };
  if (existing !== -1) store.records[existing] = record;
  else store.records.push(record);
  return k;
}
IDBObjectStore.prototype.put = function (value, key) {
  var self = this;
  return this._request(function () {
    var k = idbPut(self._store(), value, key, false);
    idbSave(self._db.name);
    return k;
  });
};
IDBObjectStore.prototype.add = function (value, key) {
  var self = this;
  return this._request(function () {
    var k = idbPut(self._store(), value, key, true);
    idbSave(self._db.name);
    return k;
  });
};
IDBObjectStore.prototype.get = function (query) {
  var self = this;
  return this._request(function () {
    var range = idbRangeOf(query);
    var entries = idbEntries(self._store());
    for (var i = 0; i < entries.length; i++) {
      if (!range || range.includes(entries[i].key)) {
        return idbClone(entries[i].value);
      }
    }
    return undefined;
  });
};
IDBObjectStore.prototype.getKey = function (query) {
  var self = this;
  return this._request(function () {
    var range = idbRangeOf(query);
    var entries = idbEntries(self._store());
    for (var i = 0; i < entries.length; i++) {
      if (!range || range.includes(entries[i].key)) {
        return entries[i].key;
      }
    }
    return undefined;
  });
};
IDBObjectStore.prototype.getAll = function (query, count) {
  var self = this;
  return this._request(function () {
    var range = idbRangeOf(query);
    var out = [];
    idbEntries(self._store()).forEach(function (e) {
      if (!range || range.includes(e.key)) {
        out.push(idbClone(e.value));
      }
    });
    return count ? out.slice(0, count) : out;
  });
};
IDBObjectStore.prototype.getAllKeys = function (query, count) {
  var self = this;
  return this._request(function () {
    var range = idbRangeOf(query);
    var out = [];
    idbEntries(self._store()).forEach(function (e) {
      if (!range || range.includes(e.key)) out.push(e.key);
    });
    return count ? out.slice(0, count) : out;
  });
};
IDBObjectStore.prototype.delete = function (query) {
  var self = this;
  return this._request(function () {
    var range = idbRangeOf(query);
    var store = self._store();
    store.records = store.records.filter(function (e) {
      return range && !range.includes(e.key);
    });
    idbSave(self._db.name);
    return undefined;
  });
};
IDBObjectStore.prototype.clear = function () {
  var self = this;
  return this._request(function () {
    self._store().records = [];
    idbSave(self._db.name);
    return undefined;
  });
};
IDBObjectStore.prototype.count = function (query) {
  var self = this;
  return this._request(function () {
    var range = idbRangeOf(query);
    return self._store().records.filter(function (e) {
      return !range || range.includes(e.key);
    }).length;
  });
};
IDBObjectStore.prototype.createIndex = function (name, keyPath,
                                                 options) {
  var store = this._store();
  store.indexes = store.indexes || {};
  if (store.indexes[name]) {
    throw domError('ConstraintError',
      'Index already exists: ' + name);
  }
  store.indexes[name] = {
    keyPath: keyPath,
    unique: !!(options && options.unique),
    multiEntry: !!(options && options.multiEntry)
  };
  this.indexNames = Object.keys(store.indexes);
  idbSave(this._db.name);
  return new IDBIndex(this._db, this._tx, this.name, name);
};
IDBObjectStore.prototype.deleteIndex = function (name) {
  var store = this._store();
  if (!store.indexes || !store.indexes[name]) {
    throw domError('NotFoundError', 'No such index: ' + name);
  }
  delete store.indexes[name];
  this.indexNames = Object.keys(store.indexes);
  idbSave(this._db.name);
};
IDBObjectStore.prototype.index = function (name) {
  var store = this._store();
  if (!store.indexes || !store.indexes[name]) {
    throw domError('NotFoundError', 'No such index: ' + name);
  }
  return new IDBIndex(this._db, this._tx, this.name, name);
};
IDBObjectStore.prototype.openCursor = function (query,
                                                direction) {
  return idbOpenCursor(this, null, query, direction, false);
};
IDBObjectStore.prototype.openKeyCursor = function (query,
                                                   direction) {
  return idbOpenCursor(this, null, query, direction, true);
};

function IDBIndex(db, tx, storeName, name) {
  this._db = db;
  this._tx = tx;
  this._storeName = storeName;
  this.name = name;
  var store = db._data.stores[storeName];
  var idx = store && store.indexes && store.indexes[name];
  this.keyPath = idx ? idx.keyPath : null;
  this.unique = idx ? !!idx.unique : false;
  this.multiEntry = idx ? !!idx.multiEntry : false;
  this.objectStore = new IDBObjectStore(db, tx, storeName);
}
IDBIndex.prototype._entries = function () {
  var store = this._db._data.stores[this._storeName];
  var keyPath = this.keyPath;
  var out = [];
  store.records.forEach(function (record) {
    var v = record.value;
    var parts = String(keyPath).split('.');
    for (var i = 0; i < parts.length; i++) {
      if (v == null) break;
      v = v[parts[i]];
    }
    if (v !== undefined) {
      out.push({ key: v, primaryKey: record.key,
                 value: record.value });
    }
  });
  out.sort(function (a, b) {
    var c = idbKeyCompare(a.key, b.key);
    return c !== 0 ? c
      : idbKeyCompare(a.primaryKey, b.primaryKey);
  });
  return out;
};
IDBIndex.prototype._request = IDBObjectStore.prototype._request;
IDBIndex.prototype.get = function (query) {
  var self = this;
  return this._request(function () {
    var range = idbRangeOf(query);
    var entries = self._entries();
    for (var i = 0; i < entries.length; i++) {
      if (!range || range.includes(entries[i].key)) {
        return idbClone(entries[i].value);
      }
    }
    return undefined;
  });
};
IDBIndex.prototype.getKey = function (query) {
  var self = this;
  return this._request(function () {
    var range = idbRangeOf(query);
    var entries = self._entries();
    for (var i = 0; i < entries.length; i++) {
      if (!range || range.includes(entries[i].key)) {
        return entries[i].primaryKey;
      }
    }
    return undefined;
  });
};
IDBIndex.prototype.getAll = function (query, count) {
  var self = this;
  return this._request(function () {
    var range = idbRangeOf(query);
    var out = [];
    self._entries().forEach(function (e) {
      if (!range || range.includes(e.key)) {
        out.push(idbClone(e.value));
      }
    });
    return count ? out.slice(0, count) : out;
  });
};
IDBIndex.prototype.getAllKeys = function (query, count) {
  var self = this;
  return this._request(function () {
    var range = idbRangeOf(query);
    var out = [];
    self._entries().forEach(function (e) {
      if (!range || range.includes(e.key)) {
        out.push(e.primaryKey);
      }
    });
    return count ? out.slice(0, count) : out;
  });
};
IDBIndex.prototype.count = function (query) {
  var self = this;
  return this._request(function () {
    var range = idbRangeOf(query);
    return self._entries().filter(function (e) {
      return !range || range.includes(e.key);
    }).length;
  });
};
IDBIndex.prototype.openCursor = function (query, direction) {
  return idbOpenCursor(this.objectStore, this, query,
                       direction, false);
};
IDBIndex.prototype.openKeyCursor = function (query, direction) {
  return idbOpenCursor(this.objectStore, this, query,
                       direction, true);
};

function idbOpenCursor(storeObj, indexObj, query, direction,
                       keyOnly) {
  var req = new IDBRequest();
  req.source = indexObj || storeObj;
  req.transaction = storeObj._tx;
  var tx = storeObj._tx;
  if (tx) tx._pending++;
  var range = idbRangeOf(query);
  var entries;
  if (indexObj) {
    entries = indexObj._entries().filter(function (e) {
      return !range || range.includes(e.key);
    });
  } else {
    entries = idbEntries(storeObj._store())
      .filter(function (e) {
        return !range || range.includes(e.key);
      })
      .map(function (e) {
        return { key: e.key, primaryKey: e.key,
                 value: e.value };
      });
  }
  if (direction === 'prev' || direction === 'prevunique') {
    entries.reverse();
  }
  var pos = 0;
  function deliver() {
    if (pos >= entries.length) {
      idbSucceed(req, null);
      if (tx) tx._requestDone();
      return;
    }
    var entry = entries[pos];
    var cursor = {
      source: indexObj || storeObj,
      direction: direction || 'next',
      key: entry.key,
      primaryKey: entry.primaryKey,
      value: keyOnly ? undefined : idbClone(entry.value),
      request: req,
      advance: function (count) {
        pos += (count || 1);
        setTimeout(deliver, 0);
      },
      continue: function (key) {
        pos++;
        if (key !== undefined) {
          while (pos < entries.length &&
                 idbKeyCompare(entries[pos].key, key) < 0) {
            pos++;
          }
        }
        setTimeout(deliver, 0);
      },
      continuePrimaryKey: function (key, primaryKey) {
        pos++;
        while (pos < entries.length &&
               (idbKeyCompare(entries[pos].key, key) < 0 ||
                (idbKeyCompare(entries[pos].key, key) === 0 &&
                 idbKeyCompare(entries[pos].primaryKey,
                               primaryKey) < 0))) {
          pos++;
        }
        setTimeout(deliver, 0);
      },
      update: function (value) {
        return storeObj.put(value, entry.primaryKey);
      },
      delete: function () {
        return storeObj.delete(entry.primaryKey);
      }
    };
    req.result = cursor;
    req.readyState = 'done';
    idbFire(req, 'success');
  }
  setTimeout(deliver, 0);
  return req;
}

function IDBTransaction(db, storeNames, mode) {
  this._db = db;
  this.db = db;
  this.mode = mode || 'readonly';
  this.objectStoreNames = storeNames.slice();
  this.error = null;
  this.oncomplete = null;
  this.onabort = null;
  this.onerror = null;
  this._listeners = {};
  this._pending = 0;
  this._finished = false;
  var self = this;
  // Complete on the next tick if no requests were made.
  setTimeout(function () { self._maybeComplete(); }, 0);
}
IDBTransaction.prototype.addEventListener =
  IDBRequest.prototype.addEventListener;
IDBTransaction.prototype.removeEventListener =
  IDBRequest.prototype.removeEventListener;
IDBTransaction.prototype.objectStore = function (name) {
  if (this.objectStoreNames.indexOf(name) === -1 ||
      !this._db._data.stores[name]) {
    throw domError('NotFoundError',
      'No such object store: ' + name);
  }
  return new IDBObjectStore(this._db, this, name);
};
IDBTransaction.prototype._requestDone = function () {
  this._pending--;
  var self = this;
  setTimeout(function () { self._maybeComplete(); }, 0);
};
IDBTransaction.prototype._maybeComplete = function () {
  if (this._finished || this._pending > 0) return;
  this._finished = true;
  idbFire(this, 'complete');
};
IDBTransaction.prototype.abort = function () {
  if (this._finished) return;
  this._finished = true;
  this.error = domError('AbortError', 'Transaction aborted');
  idbFire(this, 'abort');
};
IDBTransaction.prototype.commit = function () {
  var self = this;
  setTimeout(function () { self._maybeComplete(); }, 0);
};

function IDBDatabase(name, data) {
  this.name = name;
  this._data = data;
  this.version = data.version;
  this.objectStoreNames = Object.keys(data.stores);
  this.onversionchange = null;
  this.onclose = null;
  this._listeners = {};
  this._upgradeTx = null;
}
IDBDatabase.prototype.addEventListener =
  IDBRequest.prototype.addEventListener;
IDBDatabase.prototype.removeEventListener =
  IDBRequest.prototype.removeEventListener;
