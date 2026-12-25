---
category: Display
---

Definition list (`dl.syslist`) of system facts, made of `SysRow`s separated by hairlines. Place it inside a `Card` or `Group`.

```tsx
<SysList>
  <SysRow label="Hostname"><Chip>philae.local</Chip></SysRow>
  <SysRow label="Disk used">41 GB of 460 GB</SysRow>
</SysList>
```
