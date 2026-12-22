IDBDatabase.prototype.createObjectStore = function (name,
                                                    options) {
  if (this._data.stores[name]) {
    throw domError('ConstraintError',
      'Object store already exists: ' + name);
  }
  options = options || {};
  this._data.stores[name] = {
    keyPath: options.keyPath || null,
    autoIncrement: !!options.autoIncrement,
    nextKey: 1,
    records: [],
    indexes: {}
  };
  this.objectStoreNames = Object.keys(this._data.stores);
  idbSave(this.name);
  return new IDBObjectStore(this, this._upgradeTx, name);
};
IDBDatabase.prototype.deleteObjectStore = function (name) {
  if (!this._data.stores[name]) {
    throw domError('NotFoundError',
      'No such object store: ' + name);
  }
  delete this._data.stores[name];
  this.objectStoreNames = Object.keys(this._data.stores);
  idbSave(this.name);
};
IDBDatabase.prototype.transaction = function (storeNames, mode) {
  var names = Array.isArray(storeNames)
    ? storeNames : [storeNames];
  for (var i = 0; i < names.length; i++) {
    if (!this._data.stores[names[i]]) {
      throw domError('NotFoundError',
        'No such object store: ' + names[i]);
    }
  }
  return new IDBTransaction(this, names, mode);
};
IDBDatabase.prototype.close = function () {};

function IDBOpenDBRequest() {
  IDBRequest.call(this);
  this.onupgradeneeded = null;
  this.onblocked = null;
}
IDBOpenDBRequest.prototype = Object.create(IDBRequest.prototype);

var indexedDB = {
  open: function (name, version) {
    var req = new IDBOpenDBRequest();
    setTimeout(function () {
      var data = idbLoad(name);
      var db = new IDBDatabase(name, data);
      var targetVersion = version === undefined
        ? (data.version || 1) : version;
      if (targetVersion < data.version) {
        idbFail(req, domError('VersionError',
          'Requested version is lower than existing'));
        return;
      }
      req.result = db;
      req.transaction = null;
      if (targetVersion > data.version) {
        var oldVersion = data.version;
        var tx = new IDBTransaction(db,
          Object.keys(data.stores), 'versionchange');
        db._upgradeTx = tx;
        req.transaction = tx;
        var event = { type: 'upgradeneeded', target: req,
          currentTarget: req, oldVersion: oldVersion,
          newVersion: targetVersion,
          preventDefault: function () {},
          stopPropagation: function () {} };
        try {
          if (typeof req.onupgradeneeded === 'function') {
            req.onupgradeneeded.call(req, event);
          }
          var list = req._listeners.upgradeneeded || [];
          list.slice().forEach(function (fn) {
            fn.call(req, event);
          });
        } catch (e) {
          idbFail(req, e);
          return;
        }
        data.version = targetVersion;
        db.version = targetVersion;
        db.objectStoreNames = Object.keys(data.stores);
        idbSave(name);
        db._upgradeTx = null;
        req.transaction = null;
      }
      idbSucceed(req, db);
    }, 0);
    return req;
  },
  deleteDatabase: function (name) {
    var req = new IDBOpenDBRequest();
    setTimeout(function () {
      delete idbMemory[name];
      try {
        localStorage.removeItem('__idb__:' + name);
      } catch (e) {}
      idbSucceed(req, undefined);
    }, 0);
    return req;
  },
  databases: function () {
    var names = Object.keys(idbMemory);
    return Promise.resolve(names.map(function (name) {
      return { name: name, version: idbMemory[name].version };
    }));
  },
  cmp: function (a, b) { return idbKeyCompare(a, b); }
};
def('indexedDB', indexedDB);
def('IDBKeyRange', IDBKeyRange);
def('IDBRequest', IDBRequest);
def('IDBOpenDBRequest', IDBOpenDBRequest);
def('IDBDatabase', IDBDatabase);
def('IDBObjectStore', IDBObjectStore);
def('IDBIndex', IDBIndex);
def('IDBTransaction', IDBTransaction);
def('IDBCursor', function IDBCursor() {});
def('IDBCursorWithValue', function IDBCursorWithValue() {});
def('IDBFactory', function IDBFactory() {});

// ---------------- MessageChannel / BroadcastChannel ---------
function MessagePort() {
  this._peer = null;
  this._queue = [];
  this._started = false;
  this.onmessage = null;
  this.onmessageerror = null;
  this._listeners = {};
}
MessagePort.prototype.addEventListener = function (type, fn) {
  (this._listeners[type] = this._listeners[type] || [])
    .push(fn);
  if (type === 'message') this.start();
};
MessagePort.prototype.removeEventListener = function (type, fn) {
  var list = this._listeners[type] || [];
  var i = list.indexOf(fn);
  if (i !== -1) list.splice(i, 1);
};
MessagePort.prototype.postMessage = function (data) {
  if (!this._peer) return;
  var peer = this._peer;
  var cloned = cloneForMessage(data);
  setTimeout(function () { peer._deliver(cloned); }, 0);
};
MessagePort.prototype._deliver = function (data) {
  if (!this._started && !this.onmessage &&
      !(this._listeners.message &&
        this._listeners.message.length)) {
    this._queue.push(data);
    return;
  }
  fireMessage(this, data);
};
MessagePort.prototype.start = function () {
  this._started = true;
  var queued = this._queue;
  this._queue = [];
  var self = this;
  queued.forEach(function (data) {
    setTimeout(function () { fireMessage(self, data); }, 0);
  });
};
MessagePort.prototype.close = function () {
  this._peer = null;
};
function cloneForMessage(data) {
  if (data === null || typeof data !== 'object') return data;
  try {
    return JSON.parse(JSON.stringify(data));
  } catch (e) {
    return data;
  }
}
function fireMessage(target, data) {
  var event;
  try {
    event = new MessageEvent('message', { data: data });
  } catch (e) {
    event = { type: 'message', data: data, target: target };
  }
  if (typeof target.onmessage === 'function') {
    target.onmessage.call(target, event);
  }
  var list = (target._listeners &&
              target._listeners.message) || [];
  list.slice().forEach(function (fn) {
    fn.call(target, event);
  });
}
function MessageChannel() {
  this.port1 = new MessagePort();
  this.port2 = new MessagePort();
  this.port1._peer = this.port2;
  this.port2._peer = this.port1;
}
def('MessageChannel', MessageChannel);
def('MessagePort', MessagePort);

var broadcastChannels = {};
function BroadcastChannel(name) {
  this.name = String(name);
  this.onmessage = null;
  this.onmessageerror = null;
  this._listeners = {};
  this._closed = false;
  (broadcastChannels[this.name] =
    broadcastChannels[this.name] || []).push(this);
}
BroadcastChannel.prototype.addEventListener =
  MessagePort.prototype.addEventListener;
BroadcastChannel.prototype.removeEventListener =
  MessagePort.prototype.removeEventListener;
BroadcastChannel.prototype.postMessage = function (data) {
  if (this._closed) {
    throw domError('InvalidStateError', 'Channel is closed');
  }
  var self = this;
  var cloned = cloneForMessage(data);
  (broadcastChannels[this.name] || []).forEach(function (ch) {
    if (ch !== self && !ch._closed) {
      setTimeout(function () { fireMessage(ch, cloned); }, 0);
    }
  });
};
BroadcastChannel.prototype.close = function () {
  this._closed = true;
  var list = broadcastChannels[this.name] || [];
  var i = list.indexOf(this);
  if (i !== -1) list.splice(i, 1);
};
def('BroadcastChannel', BroadcastChannel);

// ---------------- Workers ----------------
// Same-thread closure workers: the script runs with a
// worker-like global facade (self/postMessage/onmessage/
// importScripts/fetch/setTimeout...). Blob and data: URLs.
var blobUrlRegistry = {};
if (typeof URL !== 'undefined' && URL.createObjectURL) {
  var origCreateObjectURL = URL.createObjectURL;
  URL.createObjectURL = function (blob) {
    var url = origCreateObjectURL.call(URL, blob);
    blobUrlRegistry[url] = blob;
    return url;
  };
  var origRevokeObjectURL = URL.revokeObjectURL;
  if (origRevokeObjectURL) {
    URL.revokeObjectURL = function (url) {
      delete blobUrlRegistry[url];
      return origRevokeObjectURL.call(URL, url);
    };
  }
}
function workerScriptText(url) {
  url = String(url);
  if (url.slice(0, 5) === 'data:') {
    var comma = url.indexOf(',');
    var meta = url.slice(5, comma);
    var body = url.slice(comma + 1);
    if (/;base64$/.test(meta)) return atob(body);
    return decodeURIComponent(body);
  }
  var blob = blobUrlRegistry[url];
  if (blob) {
    if (typeof blob.text === 'function') return blob.text();
    return Promise.resolve('');
  }
  return Promise.reject(new Error(
    'Worker script URL not supported (blob:/data: only): ' +
    url));
}
function Worker(url, options) {
  this.onmessage = null;
  this.onmessageerror = null;
  this.onerror = null;
  this._listeners = {};
  this._terminated = false;
  this._queue = [];
  this._ready = false;
  this._scope = null;
  var self = this;
  Promise.resolve(workerScriptText(url)).then(function (code) {
    if (self._terminated) return;
    var scope = {
      self: null,
      onmessage: null,
      postMessage: function (data) {
        if (self._terminated) return;
        var cloned = cloneForMessage(data);
        setTimeout(function () {
          fireMessage(self, cloned);
        }, 0);
      },
      importScripts: function () {
        throw new Error(
          'importScripts is not supported in LenaOS workers');
      },
      close: function () { self.terminate(); },
      addEventListener: function (type, fn) {
        if (type === 'message') scope.onmessage = fn;
      },
      removeEventListener: function () {},
      setTimeout: setTimeout,
      clearTimeout: clearTimeout,
      setInterval: setInterval,
      clearInterval: clearInterval,
      console: console,
      fetch: typeof fetch !== 'undefined' ? fetch : undefined,
      navigator: { userAgent: navigator.userAgent,
                   language: navigator.language },
      location: { href: String(url) }
    };
    scope.self = scope;
    scope.globalThis = scope;
    self._scope = scope;
    try {
      var fn = new Function('self', 'postMessage',
        'onmessage', 'importScripts', 'close', 'console',
        'setTimeout', 'clearTimeout', 'setInterval',
        'clearInterval', 'fetch', 'navigator', 'location',
        'addEventListener',
        code + '\n;return (typeof onmessage !== "undefined" ' +
        '? onmessage : null);');
      var handler = fn(scope, scope.postMessage, null,
        scope.importScripts, scope.close, console,
        setTimeout, clearTimeout, setInterval, clearInterval,
        scope.fetch, scope.navigator, scope.location,
        scope.addEventListener);
      if (typeof handler === 'function' && !scope.onmessage) {
        scope.onmessage = handler;
      }
    } catch (e) {
      self._fireError(e);
      return;
    }
    self._ready = true;
    var queued = self._queue;
    self._queue = [];
    queued.forEach(function (data) {
      self._deliver(data);
    });
  }, function (e) { self._fireError(e); });
}
Worker.prototype.addEventListener =
  MessagePort.prototype.addEventListener;
Worker.prototype.removeEventListener =
  MessagePort.prototype.removeEventListener;
Worker.prototype._fireError = function (e) {
  var event = { type: 'error',
                message: e && e.message || String(e),
                error: e, target: this };
  if (typeof this.onerror === 'function') {
    this.onerror.call(this, event);
  }
  var list = this._listeners.error || [];
  var self = this;
  list.slice().forEach(function (fn) {
    fn.call(self, event);
  });
};
Worker.prototype._deliver = function (data) {
  var scope = this._scope;
  if (!scope || this._terminated) return;
  var cloned = cloneForMessage(data);
  setTimeout(function () {
    if (typeof scope.onmessage === 'function') {
      var event;
      try {
        event = new MessageEvent('message', { data: cloned });
      } catch (e) {
        event = { type: 'message', data: cloned };
      }
      scope.onmessage.call(scope, event);
    }
  }, 0);
};
Worker.prototype.postMessage = function (data) {
  if (this._terminated) return;
  if (!this._ready) {
    this._queue.push(data);
    return;
  }
  this._deliver(data);
};
Worker.prototype.terminate = function () {
  this._terminated = true;
  this._queue = [];
};
def('Worker', Worker);
function SharedWorker(url, options) {
  this.port = new MessagePort();
  this.onerror = null;
  this._worker = new Worker(url, options);
  var worker = this._worker;
  var port = this.port;
  port._peer = {
    _deliver: function (data) { worker.postMessage(data); }
  };
  worker.onmessage = function (event) {
    fireMessage(port, event.data);
  };
}
def('SharedWorker', SharedWorker);

// ---------------- Service workers ----------------
// Registration lifecycle only: the worker script is not
// executed and fetches are not intercepted. controller
// stays null so pages do not wait on a controlling worker.
var swRegistrations = {};
function makeServiceWorker(scope) {
  return {
    scriptURL: scope,
    state: 'activated',
    onstatechange: null,
    postMessage: function () {},
    addEventListener: function () {},
    removeEventListener: function () {}
  };
}
function makeRegistration(scope) {
  var worker = makeServiceWorker(scope);
  return {
    scope: scope,
    active: worker,
    installing: null,
    waiting: null,
    updateViaCache: 'imports',
    onupdatefound: null,
    _listeners: {},
    addEventListener: function (type, fn) {
      (this._listeners[type] = this._listeners[type] || [])
        .push(fn);
    },
    removeEventListener: function () {},
    update: function () { return Promise.resolve(undefined); },
    unregister: function () {
      delete swRegistrations[scope];
      return Promise.resolve(true);
    },
    showNotification: function () {
      return Promise.resolve(undefined);
    },
    getNotifications: function () {
      return Promise.resolve([]);
    }
  };
}
var serviceWorkerContainer = {
  controller: null,
  _listeners: {},
  onmessage: null,
  oncontrollerchange: null,
  register: function (scriptURL, options) {
    var scope = (options && options.scope) ||
      String(scriptURL).replace(/[^/]*$/, '');
    if (!swRegistrations[scope]) {
      swRegistrations[scope] = makeRegistration(scope);
    }
    return Promise.resolve(swRegistrations[scope]);
  },
  getRegistration: function (scope) {
    var keys = Object.keys(swRegistrations);
    return Promise.resolve(
      keys.length ? swRegistrations[keys[0]] : undefined);
  },
  getRegistrations: function () {
    return Promise.resolve(Object.keys(swRegistrations)
      .map(function (k) { return swRegistrations[k]; }));
  },
  addEventListener: function (type, fn) {
    (this._listeners[type] = this._listeners[type] || [])
      .push(fn);
  },
  removeEventListener: function () {},
  startMessages: function () {}
};
Object.defineProperty(serviceWorkerContainer, 'ready', {
  get: function () {
    var keys = Object.keys(swRegistrations);
    return Promise.resolve(keys.length
      ? swRegistrations[keys[0]]
      : makeRegistration('/'));
  }
});
if (typeof navigator !== 'undefined' &&
    !('serviceWorker' in navigator)) {
  navigator.serviceWorker = serviceWorkerContainer;
}
def('ServiceWorkerContainer',
    function ServiceWorkerContainer() {});
def('ServiceWorkerRegistration',
    function ServiceWorkerRegistration() {});
def('ServiceWorker', function ServiceWorker() {});

// ---------------- WebRTC (same-page loopback) ----------------
var rtcPeers = {};
var rtcSeq = 0;
function RTCSessionDescription(init) {
  this.type = init && init.type;
  this.sdp = init && init.sdp;
}
RTCSessionDescription.prototype.toJSON = function () {
  return { type: this.type, sdp: this.sdp };
};
function RTCIceCandidate(init) {
  this.candidate = init && init.candidate;
  this.sdpMid = init && init.sdpMid;
  this.sdpMLineIndex = init && init.sdpMLineIndex;
}
RTCIceCandidate.prototype.toJSON = function () {
  return { candidate: this.candidate, sdpMid: this.sdpMid,
           sdpMLineIndex: this.sdpMLineIndex };
};
function RTCDataChannel(label, peer) {
  this.label = label;
  this.readyState = 'connecting';
  this.bufferedAmount = 0;
  this.binaryType = 'blob';
  this.onopen = null;
  this.onmessage = null;
  this.onclose = null;
  this.onerror = null;
  this._listeners = {};
  this._peerChannel = null;
  this._peer = peer;
}
RTCDataChannel.prototype.addEventListener =
  MessagePort.prototype.addEventListener;
RTCDataChannel.prototype.removeEventListener =
  MessagePort.prototype.removeEventListener;
RTCDataChannel.prototype.send = function (data) {
  if (this.readyState !== 'open') {
    throw domError('InvalidStateError',
      'RTCDataChannel is not open');
  }
  var peer = this._peerChannel;
  if (peer) {
    var cloned = cloneForMessage(data);
    setTimeout(function () { fireMessage(peer, cloned); }, 0);
  }
};
RTCDataChannel.prototype.close = function () {
  this.readyState = 'closed';
  if (typeof this.onclose === 'function') {
    this.onclose.call(this, { type: 'close', target: this });
  }
};
function RTCPeerConnection(config) {
  this._id = 'pc' + (++rtcSeq);
  rtcPeers[this._id] = this;
  this.signalingState = 'stable';
  this.connectionState = 'new';
  this.iceConnectionState = 'new';
  this.iceGatheringState = 'new';
  this.localDescription = null;
  this.remoteDescription = null;
  this.ondatachannel = null;
  this.onicecandidate = null;
  this.onconnectionstatechange = null;
  this.onsignalingstatechange = null;
  this.oniceconnectionstatechange = null;
  this.ontrack = null;
  this._listeners = {};
  this._channels = [];
  this._remote = null;
  this._config = config || {};
}
RTCPeerConnection.prototype.addEventListener =
  MessagePort.prototype.addEventListener;
RTCPeerConnection.prototype.removeEventListener =
  MessagePort.prototype.removeEventListener;
RTCPeerConnection.prototype._fire = function (type) {
  var handler = this['on' + type];
  var event = { type: type, target: this };
  if (typeof handler === 'function') {
    handler.call(this, event);
  }
  var list = this._listeners[type] || [];
  var self = this;
  list.slice().forEach(function (fn) {
    fn.call(self, event);
  });
};
RTCPeerConnection.prototype.createDataChannel = function (label) {
  var channel = new RTCDataChannel(String(label), this);
  this._channels.push(channel);
  return channel;
};
RTCPeerConnection.prototype.createOffer = function () {
  var sdp = 'v=0\r\no=- ' + this._id + ' 0 IN IP4 127.0.0.1\r\n' +
    's=-\r\nt=0 0\r\na=group:BUNDLE 0\r\n' +
    'm=application 9 UDP/DTLS/SCTP webrtc-datachannel\r\n' +
    'a=mid:0\r\na=sctp-port:5000\r\n';
  return Promise.resolve(
    new RTCSessionDescription({ type: 'offer', sdp: sdp }));
};
RTCPeerConnection.prototype.createAnswer = function () {
  var sdp = 'v=0\r\no=- ' + this._id + ' 0 IN IP4 127.0.0.1\r\n' +
    's=-\r\nt=0 0\r\na=group:BUNDLE 0\r\n' +
    'm=application 9 UDP/DTLS/SCTP webrtc-datachannel\r\n' +
    'a=mid:0\r\na=sctp-port:5000\r\n';
  return Promise.resolve(
    new RTCSessionDescription({ type: 'answer', sdp: sdp }));
};
RTCPeerConnection.prototype.setLocalDescription = function (desc) {
  this.localDescription = desc;
  this.signalingState = desc.type === 'offer'
    ? 'have-local-offer' : 'stable';
  this._fire('signalingstatechange');
  this._maybeConnect();
  return Promise.resolve(undefined);
};
RTCPeerConnection.prototype.setRemoteDescription = function (desc) {
  this.remoteDescription = desc;
  var m = /o=- (pc\d+) /.exec(desc.sdp || '');
  if (m && rtcPeers[m[1]] && rtcPeers[m[1]] !== this) {
    this._remote = rtcPeers[m[1]];
    this._remote._remote = this;
  }
  this.signalingState = desc.type === 'offer'
    ? 'have-remote-offer' : 'stable';
  this._fire('signalingstatechange');
  this._maybeConnect();
  return Promise.resolve(undefined);
};
RTCPeerConnection.prototype._maybeConnect = function () {
  var remote = this._remote;
  if (!remote || this.connectionState === 'connected') return;
  if (!this.localDescription || !this.remoteDescription) return;
  if (!remote.localDescription || !remote.remoteDescription) {
    return;
  }
  var self = this;
  setTimeout(function () {
    [self, remote].forEach(function (pc) {
      pc.connectionState = 'connected';
      pc.iceConnectionState = 'connected';
      pc.iceGatheringState = 'complete';
      pc._fire('connectionstatechange');
      pc._fire('iceconnectionstatechange');
    });
    // Pair data channels: channels created on either side get
    // a counterpart delivered via ondatachannel on the other.
    self._channels.forEach(function (ch) {
      if (ch._peerChannel) return;
      var counterpart = new RTCDataChannel(ch.label, remote);
      counterpart.readyState = 'open';
      ch._peerChannel = counterpart;
      counterpart._peerChannel = ch;
      ch.readyState = 'open';
      if (typeof remote.ondatachannel === 'function') {
        remote.ondatachannel.call(remote,
          { type: 'datachannel', channel: counterpart,
            target: remote });
      }
      if (typeof ch.onopen === 'function') {
        ch.onopen.call(ch, { type: 'open', target: ch });
      }
    });
    remote._channels.forEach(function (ch) {
      if (ch._peerChannel) return;
      var counterpart = new RTCDataChannel(ch.label, self);
      counterpart.readyState = 'open';
      ch._peerChannel = counterpart;
      counterpart._peerChannel = ch;
      ch.readyState = 'open';
      if (typeof self.ondatachannel === 'function') {
        self.ondatachannel.call(self,
          { type: 'datachannel', channel: counterpart,
            target: self });
      }
      if (typeof ch.onopen === 'function') {
        ch.onopen.call(ch, { type: 'open', target: ch });
      }
    });
  }, 0);
};
RTCPeerConnection.prototype.addIceCandidate = function () {
  return Promise.resolve(undefined);
};
RTCPeerConnection.prototype.addTrack = function (track) {
  return { track: track, replaceTrack: function () {
    return Promise.resolve(undefined);
  } };
};
RTCPeerConnection.prototype.getSenders = function () {
  return [];
};
RTCPeerConnection.prototype.getReceivers = function () {
  return [];
};
RTCPeerConnection.prototype.getTransceivers = function () {
  return [];
};
RTCPeerConnection.prototype.getStats = function () {
  return Promise.resolve(new Map());
};
RTCPeerConnection.prototype.close = function () {
  this.connectionState = 'closed';
  this.iceConnectionState = 'closed';
  this.signalingState = 'closed';
  delete rtcPeers[this._id];
};
RTCPeerConnection.prototype.restartIce = function () {};
RTCPeerConnection.prototype.setConfiguration = function () {};
def('RTCPeerConnection', RTCPeerConnection);
def('RTCSessionDescription', RTCSessionDescription);
def('RTCIceCandidate', RTCIceCandidate);
def('RTCDataChannel', RTCDataChannel);

// ---------------- WebXR (presence only) ----------------
var xrSystem = {
  isSessionSupported: function () {
    return Promise.resolve(false);
  },
  requestSession: function () {
    return Promise.reject(domError('NotSupportedError',
      'WebXR sessions are not supported on this device'));
  },
  addEventListener: function () {},
  removeEventListener: function () {}
};
if (typeof navigator !== 'undefined' && !('xr' in navigator)) {
  navigator.xr = xrSystem;
}
def('XRSystem', function XRSystem() {});
def('XRSession', function XRSession() {});

// ---------------- WebAssembly ----------------
var wasmPrim = G.__lenaosWasm;
if (wasmPrim) {
  delete G.__lenaosWasm;
  function CompileError(message) {
    this.message = message || '';
    this.name = 'CompileError';
  }
  CompileError.prototype = Object.create(Error.prototype);
  function LinkError(message) {
    this.message = message || '';
    this.name = 'LinkError';
  }
  LinkError.prototype = Object.create(Error.prototype);
  function RuntimeError(message) {
    this.message = message || '';
    this.name = 'RuntimeError';
  }
  RuntimeError.prototype = Object.create(Error.prototype);

  function WasmModule(bytes) {
    var info = wasmPrim.compile(bytes);
    this._id = info.id;
    this._exports = info.exports;
    this._imports = info.imports;
  }
  WasmModule.exports = function (module) {
    return module._exports.map(function (e) {
      return { name: e.name, kind: e.kind };
    });
  };
  WasmModule.imports = function (module) {
    return module._imports.map(function (i) {
      return { module: i.module, name: i.name, kind: i.kind };
    });
  };
  WasmModule.customSections = function () { return []; };

  function WasmMemory(descriptor) {
    descriptor = descriptor || {};
    this._initial = descriptor.initial || 0;
    this._maximum = descriptor.maximum;
    this._buffer = new ArrayBuffer(this._initial * 65536);
    this._instanceId = null;
    this._exportName = null;
  }
  Object.defineProperty(WasmMemory.prototype, 'buffer', {
    get: function () {
      if (this._instanceId !== null) {
        // Copy of the live memory (writes do not write back;
        // documented remainder).
        var bytes = wasmPrim.memoryBytes(this._instanceId,
                                         this._exportName);
        return bytes.buffer;
      }
      return this._buffer;
    }
  });
  WasmMemory.prototype.grow = function (delta) {
    if (this._instanceId !== null) {
      var old = wasmPrim.memoryGrow(this._instanceId,
                                    this._exportName, delta);
      if (old < 0) {
        throw new RangeError('Memory grow failed');
      }
      return old;
    }
    var oldPages = this._buffer.byteLength / 65536;
    var newPages = oldPages + delta;
    if (this._maximum !== undefined &&
        newPages > this._maximum) {
      throw new RangeError('Memory grow failed');
    }
    this._buffer = new ArrayBuffer(newPages * 65536);
    return oldPages;
  };

  function WasmTable(descriptor) {
    descriptor = descriptor || {};
    this._length = descriptor.initial || 0;
    this._instanceId = null;
    this._exportName = null;
    this._items = [];
  }
  Object.defineProperty(WasmTable.prototype, 'length', {
    get: function () {
      if (this._instanceId !== null) {
        return wasmPrim.tableInfo(this._instanceId,
                                  this._exportName).length;
      }
      return this._length;
    }
  });
  WasmTable.prototype.get = function (index) {
    if (this._instanceId !== null) {
      var info = wasmPrim.tableInfo(this._instanceId,
                                    this._exportName);
      var funcIdx = info.funcs[index];
      if (funcIdx === undefined || funcIdx < 0) return null;
      var instanceId = this._instanceId;
      return function () {
        var results = wasmPrim.callIndex(instanceId, funcIdx,
          Array.prototype.slice.call(arguments));
        return results.length === 0 ? undefined
          : results.length === 1 ? results[0] : results;
      };
    }
    return this._items[index] || null;
  };
  WasmTable.prototype.set = function (index, value) {
    this._items[index] = value;
  };
  WasmTable.prototype.grow = function (delta) {
    var old = this.length;
    this._length = old + delta;
    return old;
  };

  function WasmGlobal(descriptor, value) {
    descriptor = descriptor || {};
    this._value = value;
    this._instanceId = null;
    this._exportName = null;
    this.mutable = !!descriptor.mutable;
  }
  Object.defineProperty(WasmGlobal.prototype, 'value', {
    get: function () {
      if (this._instanceId !== null) {
        return wasmPrim.globalGet(this._instanceId,
                                  this._exportName);
      }
      return this._value;
    },
    set: function (v) {
      if (this._instanceId !== null) {
        wasmPrim.globalSet(this._instanceId, this._exportName,
                           v);
      } else {
        this._value = v;
      }
    }
  });
  WasmGlobal.prototype.valueOf = function () {
    return this.value;
  };

  function WasmInstance(module, imports) {
    imports = imports || {};
    var importFns = [];
    var importGlobals = [];
    module._imports.forEach(function (imp) {
      var ns = imports[imp.module] || {};
      var value = ns[imp.name];
      if (imp.kind === 'function') {
        if (typeof value !== 'function') {
          throw new LinkError(
            'Import ' + imp.module + '.' + imp.name +
            ' is not a function');
        }
        importFns.push(value);
      } else if (imp.kind === 'global') {
        importGlobals.push(
          value instanceof WasmGlobal ? value.value : value);
      } else {
        throw new LinkError(
          'Imported ' + imp.kind + 's are not supported: ' +
          imp.module + '.' + imp.name);
      }
    });
    var instanceId = wasmPrim.instantiate(module._id,
      importFns, importGlobals);
    this._id = instanceId;
    var exports = {};
    module._exports.forEach(function (exp) {
      if (exp.kind === 'function') {
        exports[exp.name] = function () {
          var results = wasmPrim.call(instanceId, exp.name,
            Array.prototype.slice.call(arguments));
          return results.length === 0 ? undefined
            : results.length === 1 ? results[0] : results;
        };
      } else if (exp.kind === 'memory') {
        var mem = new WasmMemory({});
        mem._instanceId = instanceId;
        mem._exportName = exp.name;
        exports[exp.name] = mem;
      } else if (exp.kind === 'global') {
        var glob = new WasmGlobal({ mutable: true });
        glob._instanceId = instanceId;
        glob._exportName = exp.name;
        exports[exp.name] = glob;
      } else if (exp.kind === 'table') {
        var table = new WasmTable({});
        table._instanceId = instanceId;
        table._exportName = exp.name;
        exports[exp.name] = table;
      }
    });
    this.exports = exports;
  }

  function bytesFrom(source) {
    if (source instanceof ArrayBuffer) {
      return new Uint8Array(source);
    }
    return source;
  }
  var WebAssembly = {
    Module: WasmModule,
    Instance: WasmInstance,
    Memory: WasmMemory,
    Table: WasmTable,
    Global: WasmGlobal,
    CompileError: CompileError,
    LinkError: LinkError,
    RuntimeError: RuntimeError,
    compile: function (source) {
      return Promise.resolve().then(function () {
        return new WasmModule(bytesFrom(source));
      });
    },
    validate: function (source) {
      try {
        return wasmPrim.validate(bytesFrom(source));
      } catch (e) {
        return false;
      }
    },
    instantiate: function (source, imports) {
      return Promise.resolve().then(function () {
        if (source instanceof WasmModule) {
          return new WasmInstance(source, imports);
        }
        var module = new WasmModule(bytesFrom(source));
        return { module: module,
                 instance: new WasmInstance(module, imports) };
      });
    },
    compileStreaming: function (source) {
      return Promise.resolve(source).then(function (response) {
        return response.arrayBuffer();
      }).then(function (buffer) {
        return new WasmModule(new Uint8Array(buffer));
      });
    },
    instantiateStreaming: function (source, imports) {
      return Promise.resolve(source).then(function (response) {
        return response.arrayBuffer();
      }).then(function (buffer) {
        return WebAssembly.instantiate(
          new Uint8Array(buffer), imports);
      });
    }
  };
  def('WebAssembly', WebAssembly);
}

// ---------------- SVG DOM helpers ----------------
// Geometry from attributes (the rasteriser already draws
// these shapes; this exposes the DOM geometry surface).
function svgNum(el, name, fallback) {
  var v = parseFloat(el.getAttribute && el.getAttribute(name));
  return isNaN(v) ? (fallback || 0) : v;
}
function svgBBox(el) {
  var tag = (el.tagName || '').toLowerCase();
  switch (tag) {
    case 'rect': case 'image': case 'foreignobject':
      return { x: svgNum(el, 'x'), y: svgNum(el, 'y'),
               width: svgNum(el, 'width'),
               height: svgNum(el, 'height') };
    case 'circle': {
      var r = svgNum(el, 'r');
      return { x: svgNum(el, 'cx') - r,
               y: svgNum(el, 'cy') - r,
               width: 2 * r, height: 2 * r };
    }
    case 'ellipse': {
      var rx = svgNum(el, 'rx'), ry = svgNum(el, 'ry');
      return { x: svgNum(el, 'cx') - rx,
               y: svgNum(el, 'cy') - ry,
               width: 2 * rx, height: 2 * ry };
    }
    case 'line': {
      var x1 = svgNum(el, 'x1'), x2 = svgNum(el, 'x2');
      var y1 = svgNum(el, 'y1'), y2 = svgNum(el, 'y2');
      return { x: Math.min(x1, x2), y: Math.min(y1, y2),
               width: Math.abs(x2 - x1),
               height: Math.abs(y2 - y1) };
    }
    case 'polyline': case 'polygon': {
      var nums = (el.getAttribute('points') || '')
        .split(/[\s,]+/).filter(Boolean).map(Number);
      return pointsBBox(nums);
    }
    case 'path': {
      var d = el.getAttribute('d') || '';
      var coords = d.match(/-?\d*\.?\d+(?:e[-+]?\d+)?/gi) || [];
      return pointsBBox(coords.map(Number));
    }
    case 'text': case 'tspan': {
      var text = el.textContent || '';
      return { x: svgNum(el, 'x'), y: svgNum(el, 'y') - 12,
               width: text.length * 7, height: 14 };
    }
    case 'svg': {
      var vb = (el.getAttribute('viewBox') || '')
        .split(/[\s,]+/).filter(Boolean).map(Number);
      if (vb.length === 4) {
        return { x: vb[0], y: vb[1], width: vb[2],
                 height: vb[3] };
      }
      return { x: 0, y: 0, width: svgNum(el, 'width'),
               height: svgNum(el, 'height') };
    }
    default: {
      // Container: union of child bboxes.
      var box = null;
      var children = el.children || [];
      for (var i = 0; i < children.length; i++) {
        var childBox = svgBBox(children[i]);
        if (!box) { box = childBox; continue; }
        var x2 = Math.max(box.x + box.width,
                          childBox.x + childBox.width);
        var y2 = Math.max(box.y + box.height,
                          childBox.y + childBox.height);
        box.x = Math.min(box.x, childBox.x);
        box.y = Math.min(box.y, childBox.y);
        box.width = x2 - box.x;
        box.height = y2 - box.y;
      }
      return box || { x: 0, y: 0, width: 0, height: 0 };
    }
  }
}
function pointsBBox(nums) {
  if (nums.length < 2) {
    return { x: 0, y: 0, width: 0, height: 0 };
  }
  var minX = Infinity, maxX = -Infinity;
  var minY = Infinity, maxY = -Infinity;
  for (var i = 0; i + 1 < nums.length; i += 2) {
    minX = Math.min(minX, nums[i]);
    maxX = Math.max(maxX, nums[i]);
    minY = Math.min(minY, nums[i + 1]);
    maxY = Math.max(maxY, nums[i + 1]);
  }
  return { x: minX, y: minY, width: maxX - minX,
           height: maxY - minY };
}
G.__lenaosSvgBBox = svgBBox;
if (typeof Element !== 'undefined' && Element.prototype) {
  if (!Element.prototype.getBBox) {
    Element.prototype.getBBox = function () {
      return svgBBox(this);
    };
  }
  if (!Element.prototype.getCTM) {
    Element.prototype.getCTM = function () {
      return { a: 1, b: 0, c: 0, d: 1, e: 0, f: 0 };
    };
    Element.prototype.getScreenCTM =
      Element.prototype.getCTM;
  }
  if (!Element.prototype.getTotalLength) {
    Element.prototype.getTotalLength = function () {
      var box = svgBBox(this);
      return 2 * (box.width + box.height);
    };
    Element.prototype.getPointAtLength = function (distance) {
      var box = svgBBox(this);
      return { x: box.x + Math.min(distance, box.width),
               y: box.y };
    };
  }
}

// ---------------- Editing helpers ----------------
// execCommand/queryCommand* are native; these fill the
// remaining surface editors probe for.
if (typeof document !== 'undefined') {
  // document is defined after the prelude in page contexts;
  // the helpers below attach lazily via getters on window.
}
def('InputEvent', typeof InputEvent !== 'undefined'
  ? InputEvent : function InputEvent(type, init) {
      this.type = type;
      this.data = init && init.data;
      this.inputType = init && init.inputType;
    });

})();
