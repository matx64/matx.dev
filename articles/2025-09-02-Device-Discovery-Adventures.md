---
title: "Device Discovery Adventures"
description: "Comparing UDP Broadcast, UDP Multicast and mDNS for device discovery."
date: 2025-09-02
---

:::tldr
**TL;DR:** If you're building device discovery, just use `mDNS`. Apple uses it, and it was the only one of the 3 options I tried that worked reliably.
:::

Recently I decided to build a file synchronization app from scratch ([synche](https://github.com/matx64/synche)) and the first requirement was to allow devices to discover each other in my local network.

Since it was my first time implementing this feature, I did some research and found 3 popular solutions: `UDP Broadcast`, `UDP Multicast` and `mDNS`.

Initially, I chose UDP Broadcast because it met my requirements and seemed very simple to implement. I ended up implementing all three after running into problems during testing.

I'll explain each solution at a high level and share my experience implementing it.

## UDP Broadcast

UDP Broadcast is a general purpose solution that _can_ be used for device discovery. A device sends a UDP packet to the network's broadcast address (e.g. `192.168.1.255` or `255.255.255.255`) and every other device on the local network receives it.

Yes, **every device in the network receives the packet**, it doesn't matter if it's actively "listening" on a UDP port or not.

With that in mind, my initial design for each peer looked like this:

1. Bind a UDP socket to `0.0.0.0:8888` and enable the socket's broadcast feature.
2. Periodically send a small _ping_ message to the broadcast address `255.255.255.255:8888`.
3. Concurrently receive and parse incoming socket messages:
   - If the sender's address is new, mark the device as discovered.
   - If the sender is already known, update its `last_seen` timestamp.
4. Periodically expire devices whose `last_seen` is older than a configured TTL (timeout).
5. If a peer gracefully shuts down the app, send a _shutdown ping_ so other devices can immediately disconnect it.

This was very simple to implement with `tokio::net::UdpSocket` and worked fine initially. Unfortunately, after some testing, I started seeing strange behavior between my MacBook and Windows desktop. The desktop received the Mac's pings and handled them correctly, but the Mac never seemed to receive the desktop's messages.

I used `Wireshark` to monitor both computers and see whether the packets at least arrived at the network interface. The desktop's packets did not appear in the Mac's capture, so the problem was below the application layer. The behavior was also intermittent. Sometimes discovery worked perfectly, other times it failed.

I tried every obvious option to fix it:

- Restarted both machines and the router.
- Adjusted firewall configs, such as enabling the required ports or disabling the firewall completely.
- Double-checked the application code, including socket options, and tried different broadcast addresses and ports.
- Tested on both wired and Wi-Fi.
- Tested broadcasting with `netcat` instead of my app.

The issue persisted, so I decided to implement a new solution. I still don't know what caused it. Maybe I missed something, or there was an issue with my hardware or drivers. If you've seen this behavior and fixed it, please email me, I'm still curious. If the fix works for me, I'll update this article with it.

## UDP Multicast

UDP Multicast is similar to UDP Broadcast, with one key difference that makes it more efficient. Broadcast sends the message to _all_ devices on the network, regardless of whether they requested it, while Multicast **only delivers it to devices that have explicitly joined a specific multicast group**.

The peer design was _identical_ to UDP Broadcast. The only change was in Tokio's `UdpSocket` options, which now required joining a multicast group (`239.255.0.1`).

Honestly, since both solutions are so similar, I kinda expected the intermittent issue to persist. It did, but in the opposite direction. Now my desktop wasn't receiving the Mac's pings, while the Mac started working properly. Again, the packets were getting lost at the network interface, not in the application.

:::update 2026-12-24
I still can't prove what caused the lost packets, but I now have a likely explanation for both cases: **network interfaces**.

- **Broadcast:** Windows is [widely reported](https://github.com/ubihazard/broadcast) to send packets for `255.255.255.255` through only one interface. If you have WSL, Hyper-V or a VPN installed, that can be the wrong one. Sending to the broadcast address of each interface (e.g. `192.168.1.255`) avoids this.
- **Multicast:** my code joined the group on every interface, but it never chose which interface to send from, so the packets only left through the default one. The fix is to send once per interface.

Two more things to know if you implement either option:

- A peer can receive its own messages. Include a device id in each message and ignore your own.
- These packets don't cross routers by default, and guest Wi-Fi networks often block traffic between devices.
:::

I moved to my last resort, mDNS. It seemed more complex to implement, but apparently it's the go-to option for device discovery nowadays.

## mDNS service discovery

When I was debugging the issue, I filtered `mdns` in Wireshark out of pure curiosity. A lot of captures appeared with, for example, my AirPods' metadata. If I'd only known that Apple relies on mDNS for device discovery (AirPods, AirDrop), I would've started here, given how well it works in their ecosystem.

mDNS is a zero-configuration protocol that lets devices discover services on a local network, using UDP Multicast packets under the hood. In short, **each device subscribes to the service types it needs and can register its own services with metadata**.

My design for each peer became very different from the previous options:

1. Initialize an mDNS Service Daemon and start browsing for my app's service type: `_synche._udp.local.`.
2. Register its own service with metadata: service type, device id, hostname, local ip and port.
3. Concurrently process incoming events from the browsed service type:
   - If the sender's address is new, mark the device as discovered.
   - On a `Service Removed` event, disconnect the peer.

The good thing about mDNS is that even if my app stops, abruptly or not, the Service Removed event will still be triggered, because it comes from the network layer and not from the app. The downside is that it isn't immediate. Even if the app explicitly calls the Daemon's `shutdown` method, the event only arrives after a certain TTL (typically 1-2 minutes).

This behavior encouraged me to add extra checks elsewhere in the app, like error handling for failed connections and retry logic during sync operations. These are best practices anyway, and they made the app more reliable.

I've been testing the mDNS implementation for weeks now and **it is working flawlessly** across my MacBook and Windows desktop, no more intermittent issues.

The only configuration I did was on macOS, to make sure the firewall wasn't blocking mDNS (just in case, remember I was tilted with the previous issues). These commands allow your app to receive incoming packets:

```sh
# allow your app in the macOS firewall
sudo /usr/libexec/ApplicationFirewall/socketfilterfw --add /path/to/your-app
sudo /usr/libexec/ApplicationFirewall/socketfilterfw --unblockapp /path/to/your-app
```

:::update 2026-12-24
Some corrections and details about mDNS:

- **The Service Removed event doesn't come from the network layer.** The mDNS library on the other device triggers it, either when the cached service record expires or when it receives a "goodbye" message. With [mdns-sd](https://crates.io/crates/mdns-sd) 0.14, the crate I used, calling `unregister` before exiting sends that goodbye, and the peer is removed after about 1 second. With only `shutdown`, or if the app crashes, it takes about 2 minutes. So call `unregister` when your app closes.
- **AirPods aren't discovered through mDNS.** They use Bluetooth, so what I saw in Wireshark probably came from another Apple device. AirDrop also [starts with Bluetooth](https://support.apple.com/guide/security/sec2261183f4), and only then uses mDNS over a direct Wi-Fi connection. AirPlay and network printers are better examples of mDNS.
- **mDNS isn't more reliable by itself.** It is UDP Multicast under the hood. It worked better for me probably because the library sends on every network interface, which my own code didn't do.
- Your app also discovers its own service, so ignore your own device id here too.
- Since macOS 15, apps also need the [Local Network permission](https://developer.apple.com/documentation/technotes/tn3179-understanding-local-network-privacy) to use broadcast, multicast or mDNS.

Synche's network code has changed completely since I wrote this article, so the links below point to the old versions described here.
:::

## Conclusion

Building device discovery for my file sync app was a very fun adventure! I started with the easier UDP Broadcast approach and ended up with mDNS.

If you're implementing the same functionality, I recommend mDNS by default, unless you have some specific requirement or limitation that won't let you use it. In my experience it was the more reliable solution.

If you want to see the actual code I used in Synche, here are the implementations I mentioned:

- [UDP Broadcast](https://github.com/matx64/synche/blob/e5bda6864c70255c1ab8962f1cb65596a2fd2ad5/src/infra/network/udp.rs)
- [UDP Multicast](https://github.com/matx64/synche/blob/26d15a8d6d701a5b81aa2180d7586344b3bb7ca8/src/infra/network/multicast.rs)
- [mDNS](https://github.com/matx64/synche/blob/5b068daafc57587260fae33cfe1afdd20682a53a/src/infra/network/mdns.rs)
