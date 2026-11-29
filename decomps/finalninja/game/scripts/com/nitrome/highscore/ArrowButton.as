package com.nitrome.highscore
{
   import com.nitrome.game.SimpleButton;
   import flash.events.MouseEvent;
   
   public class ArrowButton extends SimpleButton
   {
      
      internal var high_score_board:HighScoreBoard;
      
      public function ArrowButton()
      {
         super();
         this.high_score_board = parent as HighScoreBoard;
         visible = false;
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         if(name == "_prev_arrow")
         {
            this.high_score_board.shiftScoresPrev();
         }
         else if(name == "_next_arrow")
         {
            this.high_score_board.shiftScoresNext();
         }
      }
      
      public function hide() : void
      {
         visible = false;
      }
      
      public function show() : void
      {
         visible = true;
      }
   }
}

