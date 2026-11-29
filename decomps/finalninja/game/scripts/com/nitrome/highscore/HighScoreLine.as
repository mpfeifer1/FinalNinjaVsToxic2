package com.nitrome.highscore
{
   import flash.display.Sprite;
   import flash.events.Event;
   import flash.text.TextField;
   
   public class HighScoreLine extends Sprite
   {
      
      private var fade_count:int;
      
      private var fade_delay:int;
      
      public var _score_text:TextField;
      
      private var high_score_board:HighScoreBoard;
      
      private var rank_text:TextField;
      
      public var _rank_text:TextField;
      
      public var _name_text:TextField;
      
      private const FADE_SPEED:Number = 0.3;
      
      private var name_text:TextField;
      
      private var hidden:Boolean;
      
      private var score_text:TextField;
      
      public function HighScoreLine()
      {
         super();
         visible = false;
         this.hidden = false;
         this.score_text = getChildByName("_score_text") as TextField;
         this.name_text = getChildByName("_name_text") as TextField;
         this.rank_text = getChildByName("_rank_text") as TextField;
         this.high_score_board = parent as HighScoreBoard;
      }
      
      public function hide() : void
      {
         trace(name + " hide");
         visible = false;
         this.hidden = true;
      }
      
      public function displayData(param1:int, param2:String, param3:String) : void
      {
         var _loc4_:int = 0;
         var _loc5_:int = 0;
         var _loc6_:int = 0;
         var _loc7_:int = 0;
         trace(name + " displayData:");
         this.rank_text.text = String(param1 + ".");
         this.name_text.text = param2.toUpperCase();
         trace(param1 + "," + param2 + "," + param3);
         if(this.high_score_board.zero_fill)
         {
            _loc4_ = this.high_score_board.MAX_DIGITS;
            _loc5_ = param3.length;
            _loc6_ = _loc4_ - _loc5_;
            _loc7_ = 1;
            while(_loc7_ <= _loc6_)
            {
               param3 = "0" + param3;
               _loc7_++;
            }
            this.score_text.text = param3;
         }
         else
         {
            this.score_text.text = param3;
         }
         alpha = 0;
         visible = true;
         this.fade_delay = (param1 - 1) % this.high_score_board.NUM_LINES * int(1 / this.FADE_SPEED);
         this.fade_count = 0;
         addEventListener(Event.ENTER_FRAME,this.performFade);
      }
      
      private function performFade(param1:Event) : void
      {
         if(this.fade_count >= this.fade_delay)
         {
            alpha += this.FADE_SPEED;
            if(alpha >= 1)
            {
               param1.target.removeEventListener(Event.ENTER_FRAME,this.performFade);
            }
         }
         ++this.fade_count;
      }
   }
}

