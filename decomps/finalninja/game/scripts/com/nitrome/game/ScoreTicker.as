package com.nitrome.game
{
   import flash.display.MovieClip;
   import flash.events.Event;
   import flash.text.TextField;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1814")]
   public class ScoreTicker extends MovieClip
   {
      
      private var val:int;
      
      private var total:int;
      
      private var next_inc:int;
      
      private var count_interval:int;
      
      public var score_text:TextField;
      
      private var next_clip:String;
      
      private var inc:int;
      
      private var next_total:int;
      
      public function ScoreTicker()
      {
         super();
      }
      
      private function doCount(param1:Event) : void
      {
         this.val += this.inc;
         if(this.val >= this.total)
         {
            this.val = this.total;
            this.displayScore();
            removeEventListener(Event.ENTER_FRAME,this.doCount);
            this.onFinish();
         }
         else
         {
            this.displayScore();
         }
      }
      
      public function startCount(param1:int, param2:int) : void
      {
         this.total = param1;
         this.inc = param2;
         this.val = 0;
         addEventListener(Event.ENTER_FRAME,this.doCount,false,0,true);
      }
      
      private function displayScore() : void
      {
         this.score_text.text = String(this.val);
      }
      
      private function onFinish() : void
      {
         if(this.next_clip != null)
         {
            parent[this.next_clip].startCount(this.next_total,this.next_inc);
         }
      }
      
      public function setOnFinish(param1:String, param2:int, param3:int) : void
      {
         this.next_clip = param1;
         this.next_total = param2;
         this.next_inc = param3;
      }
   }
}

