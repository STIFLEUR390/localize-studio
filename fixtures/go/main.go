package main

import "golang.org/x/text/message"

func main() {
	p := message.NewPrinter(message.MatchLanguage("fr"))
	p.Sprintf("Bienvenue")
}
