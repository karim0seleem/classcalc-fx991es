# ClassCalc ES

**A free, open-source alternative to the Casio fx-991ES PLUS scientific calculator, made for teachers.**

ClassCalc ES is a desktop calculator for Windows, written in Rust, and a light React component for websites. The key order and the menus follow the fx-991ES PLUS C, with a clear display that is easy to read on a projector, a PC or a tablet.

<p align="center"><img src="docs/classcalc-es.png" alt="ClassCalc ES" width="300"></p>

- Fractions, roots, powers, integrals and sums written as in the book
- Equations, matrices, vectors, complex numbers, base-n
- Statistics, tables, SOLVE and CALC
- Works offline, no license needed

Made by **Eng. Karim Seleem**. See also [ClassCalc](https://github.com/karim0seleem/classcalc-fx991arx), the alternative to the fx-991ARX.

> ClassCalc ES is an independent project. It is not made by, linked to or endorsed by CASIO. "Casio" and "fx-991ES PLUS" are named only to say which calculator this is an alternative to; the names belong to their owner.

## Download

Get **ClassCalc-ES-windows.zip** from [Releases](https://github.com/karim0seleem/classcalc-fx991es/releases/latest), unzip it and open `ClassCalc-ES.exe`. Nothing to install. The program is not signed, so Windows may show a warning the first time.

## In a React website

Copy the folder [`web/react`](web/react) into the site, for example as `src/classcalc`:

```jsx
import Calculator from './classcalc';

<Calculator />
```

About 240 KB compressed, loaded only when the calculator is reached or opened. No server and no libraries other than React. Details are in [`web/README.md`](web/README.md) (in Arabic).

## Build from source

    cargo test
    cargo build --release

---

<div dir="rtl">

## بالعربي

حاسبة ديسكتوب لويندوز بنفس ترتيب زراير وقوايم وشاشة fx-991ES PLUS C، مكتوبة بلغة Rust وبتشتغل من غير إنترنت ومن غير لايسنس. ومعاها نسخة خفيفة لمواقع React في فولدر `web`.

الكود كله مكتوب من الأول. أشكال حروف الشاشة مبنية على نقط شاشة المحاكي وهو شغال، ومرسومة بقلم ناعم بدل المربعات. ومفيش أي ملف من ملفات Casio جوه المشروع.

ألوان الزراير وترتيبها على fx-991ES PLUS الأسود. القوايم والحسابات على نسخة PLUS C، وفيها دوال زيادة مش مكتوبة على الزراير: ÷R وGCD وLCM وInt وIntg وPreAns وΠ وVERIFY.

## لوحة المفاتيح

| المفتاح | الوظيفة |
|---|---|
| الأرقام و `+ - * / . ( )` | زي ما هي |
| `Enter` أو `=` | الناتج |
| `Backspace` / `Esc` | DEL / AC |
| `F1` / `F2` / `F3` | SHIFT / ALPHA / MODE |
| `s c t l g` | sin, cos, tan, ln, log |
| `^ r f x p ! , %` | أس، جذر، كسر، X، π، مضروب، فاصلة، نسبة |

## فروق عن الأصل

- في التوزيع الطبيعي (DIST) المحاكي الأصلي بيغلط بعد حوالي الرقم السابع، وهنا الناتج أدق. مثال: InvrNorm للمساحة 0.975 بتطلع 1.959963985 بدل 1.959964028.

## صور للشرح

    ClassCalc-ES.exe --keys "1 frac 3 right plus 2 eq" --shot out.png --scale 2

`S:sin` معناها SHIFT ثم sin، و `A:neg` معناها ALPHA ثم (−). أسماء الزراير في `core/src/keys.rs`.

</div>
