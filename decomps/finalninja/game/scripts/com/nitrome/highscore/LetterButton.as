package com.nitrome.highscore
{
   import com.nitrome.game.SimpleButton;
   import flash.events.Event;
   import flash.events.MouseEvent;
   import flash.text.TextField;
   
   public class LetterButton extends SimpleButton
   {
      
      public static const up_col:int = 4485631;
      
      public static const over_col:int = 16580718;
      
      public var _letter:TextField;
      
      private var letter:TextField;
      
      private var score_submit_panel:ScoreSubmitPanel;
      
      private var letter_text:String;
      
      public function LetterButton()
      {
         super();
         this.score_submit_panel = parent as ScoreSubmitPanel;
         this.letter_text = name;
         this.letter = getChildByName("_letter") as TextField;
         addEventListener(Event.ADDED_TO_STAGE,this.init);
      }
      
      private function init(param1:Event) : void
      {
         this.letter.text = this.letter_text;
         param1.target.removeEventListener(Event.ADDED_TO_STAGE,this.init);
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         this.score_submit_panel.addLetter(this.letter_text);
      }
      
      override protected function updateGraphic() : void
      {
         if(over)
         {
            this.letter.textColor = over_col;
         }
         else
         {
            this.letter.textColor = up_col;
         }
      }
   }
}

