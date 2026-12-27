#import sys: inputs

#let good = rgb("#15803d")
#let bad = rgb("#b91c1c")
#let muted = luma(90)
#let lines(s) = s.split("\n").join(linebreak())

#set document(title: inputs.title)
#set page(paper: "a4", margin: 2cm, numbering: "1 / 1")
#set text(font: ("Helvetica Neue", "Heiti TC", "Arial Unicode MS"), size: 10.5pt)
#set par(leading: 0.75em)

#text(size: 18pt, weight: "bold", inputs.title)

#text(size: 14pt, weight: "bold", fill: if inputs.passed { good } else { bad }, inputs.result)
#linebreak()
#inputs.score
#linebreak()
#text(fill: muted, inputs.pass_mark)
#if inputs.time_up != "" [
  #linebreak()
  #inputs.time_up
]

#for question in inputs.questions {
  line(length: 100%, stroke: 0.5pt + luma(200))
  block(
    sticky: true,
    text(weight: "bold", fill: if question.correct { good } else { bad }, question.heading),
  )
  block(sticky: true, lines(question.text))
  list(
    ..question.options.map(option => {
      lines(option.text)
      if option.note != "" { text(fill: muted)[ — #option.note] }
    }),
  )
  if question.explanation != "" {
    block[
      #text(weight: "bold", inputs.explanation_label)
      #linebreak()
      #lines(question.explanation)
    ]
  }
}
