# ধাপে ধাপে প্রম্পট গাইড (কখন কোন প্রম্পট দেবেন)

> পুরো অ্যাপটা ১২টা ফেজে (০–১১) বানানো হবে। প্রতিটা ফেজ শেষ হলে AI নিজেই টেস্ট করবে, `PROGRESS.md` আপডেট করবে,
> git-এ সেভ করবে (একটা "সেভ পয়েন্ট"), তারপর বাংলায় জানাবে কীভাবে আপনি নিজে টেস্ট করবেন।
> আপনার কাজ মূলত চারটা: প্রম্পট দেওয়া, AI-এর প্ল্যান দেখে "OK" বলা, অ্যাপ চালিয়ে দেখা, আর কোনো সমস্যা থাকলে জানানো।

---

## ধাপ ০ — শুরুর আগে (একবারই)
1. **কম্পিউটারে যা লাগবে** (Phase 0-তে AI নিজেই চেক করে বলবে কোনটা নেই):
   - Node.js (LTS) — https://nodejs.org
   - Git — https://git-scm.com
   - Rust — https://rustup.rs (ইনস্টলের সময় ডিফল্ট অপশনই রাখবেন)
   - Microsoft C++ Build Tools — ইনস্টল করার সময় **"Desktop development with C++"** অবশ্যই টিক দেবেন
   - WebView2 — Windows 10/11-এ সাধারণত আগে থেকেই থাকে
2. Claude Code ব্যবহার করলে: Windows Terminal খুলে লিখুন
   ```
   cd "E:\vibe coding\Claude Idea\SpaceWise"
   claude
   ```
   Antigravity ব্যবহার করলে: **File → Open Folder** দিয়ে `SpaceWise` ফোল্ডারটা খুলে Agent প্যানেল ওপেন করুন।
3. `MASTER-PROMPT.md`-এর বক্সের লেখাটা কপি করে পেস্ট করুন। ✅

---

## ধাপ ১ — প্রতিটা ফেজের জন্য একই প্রম্পট (সবচেয়ে বেশি এটাই ব্যবহার করবেন)
প্রতিটা ফেজ শুরু করার আগে Claude Code-এ **`/clear`** লিখে পুরোনো কথোপকথন মুছে নিন। এতে টোকেন অনেক কম খরচ হয়,
আর প্রজেক্টের সব জরুরি তথ্য তো ফাইলেই লেখা আছে। তারপর এই প্রম্পটটা দিন:

```text
Read CLAUDE.md and PROGRESS.md. Start the next unfinished phase from docs/07-build-plan.md.
Read only the docs listed for that phase. First show me a short plan in Bangla and wait for my OK.
After my OK: implement, run all checks, fix errors, update PROGRESS.md, git commit, and give me
a Bangla report with click-by-click test steps.
```
AI প্ল্যান দেখালে সেটা পড়ে নিন, ঠিক মনে হলে লিখুন: **`OK, শুরু করো`**

> টিপ (Claude Code): বড় ফেজে (২, ৩, ৬, ৭) **Shift+Tab** চেপে Plan Mode চালু করে নিন। এতে AI আগে পুরো প্ল্যান সাজায়, তারপর কোড লেখে।

---

## ধাপ ২ — প্রতিটা ফেজে কী হবে আর আপনি কী দেখবেন
| ফেজ | কী তৈরি হবে | আপনি কী দেখবেন / টেস্ট করবেন |
|---|---|---|
| 0 | টুল চেক, git সেটআপ | AI জানাবে কী কী ইনস্টল করতে হবে |
| 1 | অ্যাপের কাঠামো আর ডিজাইন (নমুনা ডেটা দিয়ে) | অ্যাপ খুলবে, সব পেজ ক্লিক করে দেখবেন। ডিজাইন `design/ui-mockup.html`-এর মতো লাগছে কিনা মিলিয়ে নিন |
| 2 | আসল ড্রাইভ স্ক্যান (শুধু পড়বে, কিছু মুছবে না) | C: স্ক্যান করুন। File Explorer-এ যে সাইজ দেখায় তার সঙ্গে মিলিয়ে দেখুন |
| 3 | কোনটা নিরাপদ আর কোনটা নয় তা বোঝার রুলস, হার্ড প্রোটেকশন, স্যান্ডবক্স | অ্যাপের উপরে কমলা রঙের "SANDBOX MODE" দেখাবে। নকল ফাইলগুলোতে সঠিক রং দেখাচ্ছে কিনা দেখুন |
| 4 | Smart Clean স্ক্রিন | Safe/Rebuildable/Review/Not recommended ট্যাব, প্রতিটা আইটেমে "কেন" ব্যাখ্যা। স্ক্যানের পর কিছুই আগে থেকে সিলেক্ট থাকবে না। Not recommended আইটেমে টিক দিলে সতর্কবার্তার ডায়ালগ আসবে |
| 5 | ক্যাটেগরি (Screenshots, Downloads, Videos…), বড় আর পুরোনো ফাইল, Treemap | ড্যাশবোর্ডের টাইলে ক্লিক করলে সঠিক লিস্ট আসছে কিনা |
| 6 | Dev Projects আর AI Tools পেজ | আপনার আসল প্রজেক্ট আর Antigravity/Claude-এর ফোল্ডার দেখাবে। AI আপনার PC পরীক্ষা করে (কিছু না মুছে) রিপোর্ট দেবে |
| 7 | আসল ক্লিনিং (Recycle Bin-এ যাবে), হিস্ট্রি | স্যান্ডবক্সে ক্লিন করুন, তারপর Recycle Bin থেকে ফাইল ফেরত আনা যায় কিনা দেখুন |
| 8 | ডুপ্লিকেট ফাইল খোঁজা | একই ফাইলের কপিগুলো গ্রুপ করে দেখাবে |
| 9 | Settings, বাংলা ভাষা, অ্যাডমিন মোড | EN/বাং বাটনে চাপ দিলে পুরো অ্যাপ বাংলায় বদলে যাবে |
| 10 | ফিনিশিং, স্পিড বাড়ানো, ইনস্টলার | আসল ড্রাইভ স্ক্যান করে লিস্ট দেখবেন (ক্লিন করবেন না!), ভুল কিছু চোখে পড়লে AI-কে জানাবেন। শেষে `.exe` ইনস্টলার পাবেন |
| 11 | ফাইনাল টেস্ট | `docs/06`-এর চেকলিস্ট ধরে একটা একটা করে মিলিয়ে দেখা |

---

## ধাপ ৩ — দরকারি ছোট প্রম্পটগুলো (কপি করে ব্যবহার করুন)

**🐞 কোনো এরর বা বাগ পেলে** (স্ক্রিনশট বা এরর লেখাটা সঙ্গে দিন):
```text
Bug: <এখানে লিখুন কী করেছিলেন আর কী হলো, বা এরর মেসেজ পেস্ট করুন>
Find the root cause, fix it, add a test if possible, run all checks, and explain in Bangla what was wrong.
```

**🎨 ডিজাইনে কিছু বদলাতে চাইলে:**
```text
UI change on <পেজের নাম>: <কী বদলাতে চান, যেমন "হিরো কার্ডের সংখ্যা আরও বড় করো, সবুজ বাটন দাও">.
Keep it consistent with docs/04-ui-design.md. Show me how to see the change.
```

**➕ নতুন ফিচার বা ক্যাটেগরি যোগ করতে চাইলে:**
```text
New feature idea: <আপনার আইডিয়া>. First tell me in Bangla where it fits in the plan, how risky it is,
and how many phases it affects. Update docs and PROGRESS.md only after my OK.
```

**🧭 নতুন কোনো ফোল্ডার নিয়ে সন্দেহ হলে** (যেমন "এই ফোল্ডারটা কি মুছলে সমস্যা হবে?"):
```text
Check this folder read-only (don't modify anything): <ফোল্ডারের পাথ>. Tell me in Bangla what it is,
which app owns it, and which safety level it should be. If our rules miss it, propose a new rule.
```

**⏪ কিছু ভেঙে গেলে, আগের ভালো অবস্থায় ফিরতে চাইলে:**
```text
Something broke after the last change. Show me the last 5 git commits in Bangla, recommend which one to go back to,
and do it safely only after my OK (don't lose PROGRESS.md notes).
```

**🔄 নতুন সেশন বা অন্য দিনে আবার কাজ শুরু করতে:**
```text
Read CLAUDE.md and PROGRESS.md and tell me in Bangla where we are and what's next. Don't start coding yet.
```

**🤔 কিছু বুঝতে না পারলে:**
```text
Explain in simple Bangla, like I'm not a programmer: <আপনার প্রশ্ন>
```

---

## টোকেন বাঁচানোর ৬টা নিয়ম
1. **প্রতিটা ফেজের শুরুতে `/clear` দিন।** সব জরুরি তথ্য `CLAUDE.md` আর `PROGRESS.md`-এ লেখা থাকে, তাই নতুন সেশনেও AI কিছু ভোলে না।
2. AI-কে কখনো পুরো প্রজেক্ট একসাথে পড়তে বলবেন না। প্রতিটা ফেজে শুধু দরকারি ডক পড়বে, এটা আগে থেকেই সেট করা আছে।
3. লম্বা এরর লগের পুরোটা না দিয়ে শুধু প্রথম আর শেষের ২০–৩০ লাইন দিন।
4. একটা মেসেজে একটাই কাজ দিন। "বাগ ফিক্স করো আর সাথে নতুন ফিচারও দাও" ধরনের মেসেজ দেবেন না।
5. Claude Code-এ কথোপকথন খুব লম্বা হয়ে গেলে `/compact` লিখুন।
6. প্রম্পট ইংরেজিতে দিলে টোকেন কম লাগে। তবে বাংলায় লিখলেও AI ঠিকই বুঝবে।

## ⚠️ নিরাপত্তা নিয়ে মনে রাখবেন
- অ্যাপ বানানোর পুরো সময়টায় কিছু মোছা হবে শুধু স্যান্ডবক্সের নকল ফাইলে (`%TEMP%\spacewise-sandbox`)। আপনার আসল ফাইল কেউ ছোঁবে না।
- AI যদি কখনো আপনার আসল ফোল্ডারে কিছু মুছতে চায়, **না** বলুন আর মনে করিয়ে দিন: "Follow CLAUDE.md safety rules".
- Phase 10-এ আসল ড্রাইভ স্ক্যান করবেন, কিন্তু প্রথমবার শুধু লিস্টটা দেখবেন, Clean চাপবেন না।
