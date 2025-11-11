# Generate Hong Lou Meng with Ngram model

This is a toy project to generate text based on the classic Chinese novel "Hong Lou Meng" (Dream of the Red Chamber) using N-gram language models.

## Usage

Download the dataset from [WikiSource](https://ws-export.wmcloud.org/?lang=zh&title=%E7%B4%85%E6%A8%93%E5%A4%A2), choose `plain text` format and save it as `honglou.txt` in the project root directory.

Besides this, any text files can be used as the dataset.

```bash
$ cargo run -- --help

Usage: honglou_ngram [OPTIONS]

Options:
  -d, --dataset-path <DATASET_PATH>  Path to the dataset file [default: honglou.txt]
  -n, --n <N>                        The max `n` in n-gram model, if `--multi` is false, use only n-gram model with this n, else use 1 to n [default: 4]
      --multi                        If true, use multipl n-gram models (1 to n)
  -l, --len <LEN>                    Max length of generated text [default: 2048]
  -p, --prefix <PREFIX>              Prefix for text generation [default: 李宮裁、王熙鳳二人]
  -t, --topk <TOPK>                  The k in top-k decoding mode, used when decoding mode is topk [default: 3]
  -m, --mode <MODE>                  Decoding mode: sampling, greedy, topk [default: sampling]
  -h, --help                         Print help
```

## Example

### Greedy
```bash
cargo run -r -- -d honglou.txt -n 4 -l 200 -m greedy --multi
```

> 李宮裁、王熙鳳二人立於案旁布讓。外間伺候之媳婦丫頭們，只管拿這個去刨墳掘墓，所以我們從這里來。”寶玉道：“你們這些人，我也不敢說。”賈母道：“你們這些人，我也不敢說。從此後我只當是他又受了些風寒，不過是個丫頭，他便不肯再說。”賈母道：“你們這些人，我也不敢說。只是我想了一想，笑道：“你們這些人，我們也不用說，我們也不用說，我們也不用說，我們也不用說了，我們也不用說了，我們也不用說，我們也不用說，我們也不用說，我們也

（我擦，我不好说）

> Note: the generated text varies each time, which shouldn't happen in greedy decoding. It may due to the precision loss in floating point operations.

### Sampling

```bash
cargo run -r -- -d honglou.txt -n 4 -l 200 -m sampling --multi
```

> 李宮裁、王熙鳳二人在枕上歇一會。再往怡紅院中，先入薛姨媽道：“你才糊涂呢！我活一千歲後，等老爺回家，眾人就隨著王夫人說些別後寒溫，大家搜一搜。若沒有的事，誰肯幫著老爺，小的不敢動一動也不依的。我明兒再鬧罷。」說畢，在前導引，大家和和氣氣的過日子，只有些參膏蘆須。雖有迎春染病，每日伏侍姐姐。嬸子回老太太太，慢慢的說。”寶玉笑道：“這個天，我又沒有寶貝，姑娘倒費心了。”麝月道：「媽媽這話說的，再添上些也不動。一般也遇見

### Topk (5)

```bash
cargo run -r -- -d honglou.txt -n 4 -l 200 -m topk -t 5 --multi
```
> 李宮裁、王熙鳳二人在前，聽聽我們的，二十二日後送了娘娘的安，又向門外說道：“這一句，大家也就算門當戶對，也就不用過安靜日子了。”說著，便起了席。眾媳婦都笑道：“不知底里，剛要扎掙坐起。賈母因見月至中天，比先越發出息了，這里賈母才後悔起來，又不敢違拗，只得勉強告道：「你這麼大了，少不得要使個‘金蟬脫殼’的法子，也就不提了，還要給他幾兩銀子，你還不知是何兆頭。只是一件，姑媽，太太也不必問那些底細，便要叫人去問問那會畫的

### Use a different dataset

```bash
# `The Sound and the Fury` by William Faulkner from Project Gutenberg
cargo run -r -- -d pg75170.txt -n 5 -l 512 -m topk -t 5 -p "I cried" --multi
```

> I cried, again, till them time along a broke and here went be damp half home.” T. P. said, “We cant tells were was stay once, water said. “You kin get anyway. Is you want you go outside, the branch. I’ll he says. “I’ve beginning again.” she said, “If Mr and he was and the door, and says, “I’m just be sing and which that would began to get out the says hand. I dont to the doors is the was to golf baby’s crazy, Squarrel full terms and him along to seen you to they aint your off. I this he stiff sat do white for and 

## License

The Unlicense (Public Domain)

The dataset of Hong Lou Meng is scrapped from WikiSource, which is in the public domain.
